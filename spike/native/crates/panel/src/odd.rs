//! The window for a check that isn't a price: a quest item's notes, an item
//! too new for the data, one that can't be read, and no league to price in.
use woke_ui::places::Placed as _;
use super::frame::{Frame, Framed, note_box, shell};
use super::listings::Market;
use super::ninja::coin_file;
use super::{Kit, Panel, PanelEvent, Sources};
use gpui::{AnyElement, App, ClipboardItem, Context, Div, Entity, EventEmitter, FontWeight, ScrollHandle, Subscription, Task, Window, canvas, div, prelude::*, px, relative};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use woke_core::Namespace;
use woke_net::client::{Search, trade_link};
use woke_net::js;
use woke_net::prices::worth::Worth;
use woke_net::table::rows::{short_age, sort_by_value};
use woke_net::trade::listing::Listing;
use woke_price::odd::{NewItem, QuestItem, QuestTable, Section, quest_name, quest_sections};
use woke_ui::art;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{button, item_picture, picture, tip};

/// A known item the price check has no price for: not searched by name either.
pub const UNSUPPORTED: &str = "woke.unsupported";

enum Found { Loading, Failed(String), Done { total: f64, rows: Vec<Listing> } }
enum Notes { Loading, Failed, Read(Option<(QuestItem, Vec<Section>)>) }
enum Kind {
    NoLeague,
    Quest { name: String, notes: Notes },
    New { item: NewItem, found: Found },
    Bad { unknown: bool, search: Option<NewItem> },
}

pub struct Odd {
    kit: Arc<Kit>,
    text: String,
    league: String,
    kind: Kind,
    pub frame: Frame,
    market: Option<Market>,
    pinned: bool,
    copied: bool,
    scroll: ScrollHandle,
    work: Option<Task<()>>,
}
impl EventEmitter<PanelEvent> for Odd {}
impl Framed for Odd {
    fn frame(&mut self) -> &mut Frame { &mut self.frame }
    fn pinned(&self) -> bool { self.pinned }
    fn league(&self) -> String { self.league.clone() }
    // An item that was read has its own window.
    fn told(&mut self, _: &'static str, _: super::ties::Undo, _: &mut Context<Self>) {}
}

/// Each game's quest items, read the first time one is checked.
static QUESTS: [OnceLock<QuestTable>; 2] = [OnceLock::new(), OnceLock::new()];

impl Odd {
    /// `error`: why the item isn't priced; none when only the league is missing.
    pub fn new(kit: Arc<Kit>, text: &str, error: Option<&str>, league: String, market: Option<Market>, sources: Option<&Sources>, cx: &mut Context<Self>) -> Odd {
        let mut frame = Frame::new(kit.data.is_poe2());
        // The trade allowance shows only under an item that was read.
        if error.is_none() { frame.client = market.as_ref().map(|m| m.client.clone()) }
        if let Some(s) = sources { frame.leagues = s.leagues.clone() }
        let known = |n: &str| kit.data.items_by_ref(Namespace::Gem, n).is_some_and(|l| !l.is_empty());
        let unknown = matches!(error, Some("item.unknown" | UNSUPPORTED));
        let new = (error != Some(UNSUPPORTED)).then(|| NewItem::read(text, known)).flatten();
        let kind = match (error, quest_name(text)) {
            (None, _) => Kind::NoLeague,
            (_, Some(name)) => Kind::Quest { name, notes: Notes::Loading },
            _ => match new {
                Some(item) if unknown && !league.is_empty() => Kind::New { item, found: Found::Loading },
                search => Kind::Bad { unknown, search: search.filter(|q| !q.transfigured && !league.is_empty()) },
            },
        };
        let mut odd = Odd { kit, text: text.into(), league, kind, frame, market, pinned: false, copied: false, scroll: ScrollHandle::new(), work: None };
        odd.load(cx);
        odd
    }
    pub fn set_pinned(&mut self, on: bool, cx: &mut Context<Self>) {
        self.pinned = on;
        cx.notify();
    }
    /// Its notes or its listings are in, or have failed.
    pub fn settled(&self) -> bool {
        !matches!(&self.kind, Kind::Quest { notes: Notes::Loading, .. } | Kind::New { found: Found::Loading, item: NewItem { transfigured: false, .. } })
    }
    /// For drawing off screen.
    pub fn show(&mut self, step: &str, cx: &mut Context<Self>) {
        if step == "failed-notes" && let Kind::Quest { notes, .. } = &mut self.kind { *notes = Notes::Failed }
        self.frame.step(step);
        cx.notify();
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        match &mut self.kind {
            Kind::Quest { name, notes } => {
                let (poe2, name) = (self.kit.data.is_poe2(), name.clone());
                let look = move |t: &QuestTable| t.find(&name).map(|q| (q.clone(), quest_sections(q)));
                if let Some(table) = QUESTS[usize::from(poe2)].get() { *notes = Notes::Read(look(table)); return }
                *notes = Notes::Loading;
                let file = self.kit.files().join(if poe2 { "poe2/quest-items.json" } else { "quest-items.json" });
                let read = cx.background_spawn(async move { QuestTable::read(&std::fs::read_to_string(file).map_err(|e| e.to_string())?) });
                self.work = Some(cx.spawn(async move |this, cx| {
                    let read = read.await;
                    let _ = this.update(cx, |this, cx| {
                        if let Kind::Quest { notes, .. } = &mut this.kind {
                            *notes = match read { Ok(t) => Notes::Read(look(QUESTS[usize::from(poe2)].get_or_init(|| t))), Err(_) => Notes::Failed };
                        }
                        cx.notify();
                    });
                }));
            }
            // As today's app: one search when the window opens. A transfigured gem has nothing to find.
            Kind::New { item, found } if !item.transfigured => {
                let Some(market) = self.market.clone() else { return };
                *found = Found::Loading;
                market.client.count_as(format!("={}", item.name.as_deref().unwrap_or(&item.r#type)));
                let ask = Search { body: item.body(), league: self.league.clone(), fresh: false, as_is: false };
                self.work = Some(cx.spawn(async move |this, cx| {
                    let asked = async {
                        let hits = market.client.search(ask).await?;
                        let ids: Vec<String> = hits.result.iter().take(10).cloned().collect();
                        let listed = if ids.is_empty() { vec![] } else { market.client.fetch(hits.id.clone(), ids, false).await? };
                        Ok::<_, String>((hits.total, listed))
                    }.await;
                    let _ = this.update(cx, |this, cx| {
                        let worth = this.worth();
                        if let Kind::New { found, .. } = &mut this.kind {
                            *found = match asked {
                                Ok((total, listed)) => {
                                    let mut rows: Vec<Listing> = listed.into_iter().filter(|l| !l.is_mine).collect();
                                    if let Some(w) = worth.filter(|w| w.chaos(1., "divine").is_some()) { sort_by_value(&mut rows, |l| w.chaos(l.price_amount, &l.price_currency)) }
                                    rows.truncate(6);
                                    Found::Done { total, rows }
                                }
                                Err(e) => Found::Failed(e),
                            };
                        }
                        cx.notify();
                    });
                }));
            }
            _ => {}
        }
        cx.notify();
    }
    fn worth(&self) -> Option<Worth> {
        Some(Worth::from_book(&self.market.as_ref()?.prices.book(), self.kit.unit(), &self.league))
    }
    fn link(&self, item: &NewItem) -> String {
        let opts = self.market.as_ref().map(|m| m.client.options()).unwrap_or_else(|| woke_net::ClientOptions { poe2: self.kit.data.is_poe2(), ..Default::default() });
        trade_link(&opts, &self.league, &item.link_body(), None)
    }
    fn copy(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.text.clone()));
        self.copied = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            let _ = this.update(cx, |this, cx| { this.copied = false; cx.notify() });
        }).detach();
        cx.notify();
    }

    // ---- what is drawn ----

    fn quest(&self, name: &str, notes: &Notes, cx: &mut Context<Self>) -> Div {
        let wrap = div().px(px(16.)).py(px(12.)).flex().flex_col();
        let head = |art: Option<&str>| div().flex().items_center().gap(px(8.)).mb(px(8.)).children(art.map(|a| item_picture(a, 32.)));
        match notes {
            Notes::Read(Some((q, sections))) => wrap.child(head(q.art.as_deref()).body(LG).child(q.name.clone())).child(self.quest_tip(q)).children(sections.iter().map(section)),
            Notes::Failed => wrap.child(note_box(DOWN, '\u{f06a}', "Couldn't read the quest item notes",
                vec![button("quest-again").child(icon('\u{f01e}', px(10.))).child("Try again").on_click(cx.listener(|this, _, _, cx| this.load(cx))).into_any_element()])),
            _ => {
                let none = matches!(notes, Notes::Read(None));
                let grey = |w: f32| div().h(px(10.)).w(relative(w)).rounded(px(2.)).bg(CHIP_ON);
                wrap.child(head(None).when(!none, |d| d.child(div().size(px(32.)).flex_none().rounded(px(2.)).bg(CHIP_ON)))
                    .child(div().flex().flex_col().min_w_0().child(div().body(LG).text_color(QUEST).child(name.to_string()))
                        .child(div().flex().items_center().gap(px(8.)).num(SM).text_color(DIM).child("Quest item").when(none, |d| d.child(small_chip("No notes yet").opacity(0.75))))))
                    .when(!none, |d| d.children([0.78, 0.64, 0.70].map(|w| div().h(look::tall(26.)).flex().items_center().border_b_1().border_color(LINE_SOFT).child(grey(w)))))
            }
        }
    }
    /// The item as the game's tooltip shows it.
    fn quest_tip(&self, q: &QuestItem) -> Div {
        let poe2 = self.kit.data.is_poe2();
        let bar = ["left", "middle", "right"].map(|side| poe2.then(|| art::image(&format!("item-frame/poe2/header-quest-{side}.png"))).flatten());
        let edge = if poe2 { ca(0xffffff, 0.06) } else { ca(0x4ae63a, 0.55) };
        div().flex().justify_center().child(div().min_w(px(240.)).max_w_full().flex().flex_col().bg(TIP_BG).border_1().border_color(edge)
            .child(div().relative().h(look::tall(34.)).px(px(34.)).flex().items_center().justify_center().label(px(17.)).text_color(QUEST)
                .child(canvas(|_, _, _| (), move |b, _, w, _| {
                    let [Some(left), Some(middle), Some(right)] = &bar else { return w.paint_quad(gpui::fill(b, gpui::Hsla::from(ca(0x4ae63a, 0.12)))) };
                    let (x, y, wide, h) = (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height));
                    let scaled = |img: &gpui::RenderImage| { let s = img.size(0); s.width.0 as f32 * h / s.height.0 as f32 };
                    let m = scaled(middle);
                    art::tile(w, middle, b, (m, h), ((wide - m) / 2., 0.));
                    art::whole(w, right, art::rect(x + wide - scaled(right), y, scaled(right), h));
                    art::whole(w, left, art::rect(x, y, scaled(left), h));
                }).absolute().top_0().left_0().size_full())
                .child(div().relative().child(q.name.clone())))
            .child(div().px(px(14.)).py(px(8.)).flex().flex_col().items_center().gap(px(6.))
                .children(q.flavour.as_ref().map(|f| div().flex().flex_col().items_center().font_family("Fontin").italic().text_size(px(14.)).text_color(UNIQUE).children(f.split('\n').map(str::to_string))))
                .children(q.art.as_ref().map(|a| item_picture(a, 78.)))))
    }

    fn new_item(&self, item: &NewItem, found: &Found, cx: &mut Context<Self>) -> Div {
        let poe2 = self.kit.data.is_poe2();
        let count = match found { Found::Done { total, .. } if !item.transfigured => Some(js::locale(*total)), _ => None };
        let out = div().m(px(16.)).flex().flex_col().gap(px(8.))
            .child(div().flex().items_start().justify_between().gap(px(8.)).child(div().min_w_0().body(px(16.)).flex().flex_col()
                .children(item.name.clone().map(|n| div().truncate().text_color(UNIQUE).child(n)))
                .child(div().truncate().when(item.name.is_some(), |d| d.text_color(DIM)).child(item.r#type.clone())))
                .children(count.map(|n| div().placed("new-count").flex_none().px(px(6.)).num(SM).text_color(DIM).bg(CHIP_GROUND).rounded(px(8.)).tooltip(tip(format!("{n} listed on the trade site"))).child(n))))
            .child(div().flex().child(small_chip(item.note_short()).placed("new-note").child(icon('\u{f05a}', px(10.))).flex_row_reverse().tooltip(tip(item.note()))));
        if item.transfigured { return out }
        let body = match found {
            Found::Loading => div().flex().flex_col().gap(px(6.)).children((0..3).map(|_| div().h(look::tall(20.)).bg(CHIP_ON).rounded(px(2.)))),
            Found::Failed(e) => note_box(DOWN, '\u{f06a}', format!("Trade search failed: {e}"),
                vec![button("new-again").child(icon('\u{f01e}', px(10.))).child("Try again").on_click(cx.listener(|this, _, _, cx| this.load(cx))).into_any_element()]),
            Found::Done { rows, .. } => {
                let (worth, now) = (self.worth(), self.market.as_ref().map_or(0., |m| m.client.now()));
                div().flex().flex_col().children(rows.iter().enumerate().map(|(i, l)| {
                    let coin = match l.price_currency.as_str() { "chaos" => Some("c"), "divine" => Some("div"), "exalted" => Some("ex"), _ => None };
                    let age = l.indexed_at.as_deref().and_then(js::date_parse).map_or(l.relative_date.clone(), |t| short_age((now - t).max(0.)));
                    div().flex().items_center().gap(px(8.)).h(look::tall(26.)).num(MD).border_b_1().border_color(LINE_SOFT)
                        .child(div().flex().flex_none().items_center().gap(px(3.)).child(js::locale((l.price_amount * 100.).round() / 100.)).children(coin.map(|u| picture(coin_file(u, poe2), 16.)))
                            .child(div().label(SM).text_color(DIM).child(coin.map_or(l.price_currency.clone(), Into::into))))
                        .child(div().flex_1().text_size(SM).text_color(FAINT).children(worth.as_ref().and_then(|w| w.your_unit(l.price_amount, &l.price_currency))))
                        .child(div().placed(("new-age", i)).flex_none().text_color(FAINT).tooltip(tip(l.relative_date.clone())).child(age))
                }))
            }
        };
        let link = self.link(item);
        out.child(body).child(div().flex().child(button("new-open").child(icon('\u{f35d}', px(11.))).child("Open on trade site").on_click(move |_, _, cx| woke_ui::open_link(&link, cx))))
    }

    fn bad(&self, unknown: bool, search: Option<&NewItem>, cx: &mut Context<Self>) -> Div {
        let (name, help) = if unknown {
            ("Unknown Item", "If this Item was introduced in this League, it will likely be supported in the next app update.")
        } else {
            ("An error occurred while parsing the item", "This is probably a bug and you can report it on GitHub.")
        };
        let link = search.map(|q| self.link(q));
        div().flex().flex_col()
            .child(div().m(px(16.)).px(px(16.)).py(px(8.)).border_1().border_color(c(0xfc8181)).rounded(px(4.)).body(MD).child(div().text_color(c(0xfc8181)).child(name)).child(help))
            .child(div().mx(px(16.)).flex().flex_wrap().gap(px(8.))
                .children(link.map(|url| button("bad-search").child(icon('\u{f35d}', px(10.))).child("Search on trade").on_click(move |_, _, cx| woke_ui::open_link(&url, cx))))
                .child(button("bad-copy").child(icon(if self.copied { '\u{f00c}' } else { '\u{f0c5}' }, px(10.))).child(if self.copied { "Copied" } else { "Copy text" }).on_click(cx.listener(|this, _, _, cx| this.copy(cx)))))
            .child(div().m(px(16.)).p(px(8.)).bg(WELL).rounded(px(4.)).num(MD).line_height(relative(1.5)).overflow_hidden().flex().flex_col()
                .children(self.text.trim_end().lines().map(|l| div().min_h(px(19.5)).child(l.trim_end().to_string()))))
    }
}

fn small_chip(text: &'static str) -> Div {
    div().flex().flex_none().items_center().gap(px(4.)).px(px(6.)).h(look::tall(18.)).num(XS).font_weight(FontWeight::NORMAL).text_color(DIM).bg(CHIP_GROUND).border_1().border_color(CHIP_LINE).rounded(px(2.)).child(text)
}
fn section(s: &Section) -> Div {
    div().mt(px(8.)).flex().flex_col()
        .children(s.label.map(|l| div().pb(px(2.)).border_b_1().border_color(LINE).num(XS).text_color(DIM).child(l.to_uppercase())))
        .children(s.rows.iter().map(|(label, value)| div().flex().items_center().justify_between().gap(px(12.)).min_h(px(26.)).py(px(2.)).border_b_1().border_color(LINE_SOFT).num(MD)
            .child(div().flex_none().max_w(relative(0.6)).text_color(DIM).child(label.clone())).child(div().min_w_0().max_w(relative(0.72)).text_right().child(value.clone()))))
        .children(s.text.iter().map(|t| div().my(px(4.)).num(MD).child(t.clone())))
}

impl Render for Odd {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        woke_ui::look::draws(self.kit.data.is_poe2());
        let body = match &self.kind {
            Kind::NoLeague => div(),
            Kind::Quest { name, notes } => self.quest(name, notes, cx),
            Kind::New { item, found } => self.new_item(item, found, cx),
            Kind::Bad { unknown, search } => self.bad(*unknown, search.as_ref(), cx),
        };
        let scroll = self.scroll.clone();
        shell(self, &scroll, None, vec![], body, None, None, window, cx)
            .on_action(cx.listener(|this, _: &super::Escape, _, cx| if this.frame.shut() { cx.notify() } else { cx.propagate() }))
    }
}

/// What a press of the key opened: a price check, or something else to say.
#[derive(Clone)]
pub enum View { Check(Entity<Panel>), Odd(Entity<Odd>) }
impl View {
    /// Escape, for what lies over it: see `Panel::back_out`.
    pub fn back_out(&self, w: &mut Window, cx: &mut App) -> bool {
        match self {
            View::Check(p) => p.update(cx, |p, cx| p.back_out(w, cx)),
            View::Odd(p) => p.update(cx, |p, cx| { let shut = p.frame.shut(); if shut { cx.notify() } shut }),
        }
    }
    pub fn frame<R>(&self, cx: &mut App, f: impl FnOnce(&mut Frame) -> R) -> R {
        match self {
            View::Check(p) => p.update(cx, |p, cx| {
                let was = p.frame.width;
                let r = f(&mut p.frame);
                if was != p.frame.width { p.width_changed(cx) } else { cx.notify() }
                r
            }),
            View::Odd(o) => o.update(cx, |o, cx| { cx.notify(); f(&mut o.frame) }),
        }
    }
    pub fn set_pinned(&self, on: bool, cx: &mut App) {
        match self { View::Check(p) => p.update(cx, |p, cx| p.set_pinned(on, cx)), View::Odd(o) => o.update(cx, |o, cx| o.set_pinned(on, cx)) }
    }
    pub fn prices_changed(&self, cx: &mut App) {
        match self { View::Check(p) => p.update(cx, |p, cx| p.prices_changed(cx)), View::Odd(o) => o.update(cx, |_, cx| cx.notify()) }
    }
    pub fn draw(&self) -> AnyElement {
        match self { View::Check(p) => p.clone().into_any_element(), View::Odd(o) => o.clone().into_any_element() }
    }
    pub fn listen<T: 'static>(&self, cx: &mut Context<T>, told: impl Fn(&mut T, &PanelEvent, &mut Context<T>) + 'static) -> Subscription {
        match self { View::Check(p) => cx.subscribe(p, move |this, _, e, cx| told(this, e, cx)), View::Odd(o) => cx.subscribe(o, move |this, _, e, cx| told(this, e, cx)) }
    }
}
