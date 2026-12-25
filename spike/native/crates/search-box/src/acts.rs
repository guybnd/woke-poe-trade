//! What Enter, the keys and the side's buttons do.
use crate::given::Given;
use crate::model::Want;
use crate::{Event, SearchBox};
use gpui::{ClipboardItem, Context, Pixels, Point, point, px};
use std::rc::Rc;
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace, ParsedItem};
use woke_net::prices::list::Item;
use woke_net::related::made::{make, unique_mods};
use woke_net::related::{item_url, wiki_url};
use woke_panel::ties::{MenuTies, Ties};
use woke_search::found::{Act, Entry, What};
use woke_search::items::plain_name;
use woke_search::lines::{Line, Lines, Pin};
use woke_search_rows::{Card, CardItem, Does};
use woke_ui::parts::on;

/// A key pressed. One that comes before what was just typed is found waits for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press { Enter, Trade, Check, Stash, Copy, Pin, Craft, Remove, Step(bool), Chip(bool) }

const NO_LEAGUE: &str = "Pick a league in the settings first";
const NO_CHECK: &str = "Can't price check this here: try the trade site";

fn ties(cx: &gpui::App) -> Option<Rc<dyn MenuTies>> { cx.try_global::<Ties>()?.menu.clone() }
/// A pretend copy of it for the price check. `variant`: which of a unique's versions. Reads files.
fn made(data: &GameData, info: &Arc<BaseType>, variant: Option<&str>) -> Option<ParsedItem> {
    let tips = (info.namespace == Namespace::Unique).then(|| woke_panel::related::read_tips(data)).flatten();
    let mods = tips.and_then(|t| unique_mods(data, t, info, variant));
    make(data, info, false, mods.as_ref())
}

/// How one of the same name is meant when the player acts on the picked row.
pub(crate) struct Picked { pub name: String, pub info: Option<Arc<BaseType>>, /** Only its Foulborn copies. */ pub foul: bool, pub checks: bool }

impl SearchBox {
    pub(crate) fn say(&self, words: impl Into<gpui::SharedString>, cx: &mut Context<Self>) { cx.emit(Event::Say(words.into(), None)) }

    /// The picked row as an item, card or not.
    pub(crate) fn picked_item(&self) -> Option<Picked> {
        let e = self.model.entry()?;
        let (_, name) = e.item()?;
        let d = self.detail.as_deref().filter(|d| d.id == e.id);
        let g = self.given.as_ref()?;
        let info = match d { Some(d) => d.info.clone(), None => crate::detail::info_of(g.data(), e) };
        let foul = plain_name(&e.name) != e.name || self.foul.is_some();
        let checks = match &e.what { What::Card(c) => checks(c), _ => !foul && (self.viscera(e).is_some() || info.as_ref().is_some_and(|i| i.namespace == Namespace::Unique || woke_net::related::made::can_make(i, g.poe2()))) };
        Some(Picked { name: if matches!(e.what, What::Card(_)) { name.into() } else { e.name.clone() }, info, foul, checks })
    }
    /// The picked card's item, PoE 2's.
    pub(crate) fn card_item(&self) -> Option<&CardItem> { match &self.model.entry()?.what { What::Card(c) => c.item.as_ref(), _ => None } }
    /// The craft key, when the picked row is something Craft takes. "" for none.
    pub(crate) fn craft_key(&self) -> Option<String> {
        let (g, it) = (self.given.as_ref()?, self.picked_item()?);
        g.craft.clone().filter(|_| it.info.is_some_and(|i| crafts(g.data(), &i)))
    }
    /// A Viscera as if one of that version was copied.
    fn viscera(&self, e: &Entry) -> Option<String> {
        let g = self.given.as_ref().filter(|g| !g.poe2() && g.settings.module_on("wickerman"))?;
        let (name, effect) = match &e.what { What::Price(p) => (&*p.name, (p.prices.len() == 1).then(|| &*p.prices[0].variant)), What::Item(t) => (&*t.ref_name, None), _ => return None };
        woke_search::answers::viscera_text(&g.search.world, name, effect)
    }

    pub(crate) fn press(&mut self, p: Press, cx: &mut Context<Self>) {
        if self.waits(cx) && self.queue.len() < 20 { return self.queue.push(p) }
        self.do_press(p, cx);
    }
    pub(crate) fn do_press(&mut self, p: Press, cx: &mut Context<Self>) {
        match p {
            Press::Step(down) => { self.model.step(down); self.moved = true; self.picked(cx) }
            Press::Chip(on) => { self.model.step_chip(on); self.picked(cx) }
            Press::Enter => self.run(cx),
            Press::Trade => if self.picked_item().is_some() { self.trade(cx) } else { self.run(cx) },
            Press::Check => match self.picked_item() { Some(it) if it.checks => self.check(None, cx), Some(_) => {} None => self.run(cx) },
            Press::Stash => self.stash(cx),
            Press::Copy => self.copy_name(cx),
            Press::Pin => if let Some(i) = self.to_pin() { self.pin(&i, cx) },
            Press::Craft => self.craft(None, cx),
            Press::Remove => self.remove(cx),
        }
    }

    /// Does what the picked row is for: an item's price check, or else the trade site.
    pub(crate) fn run(&mut self, cx: &mut Context<Self>) {
        use crate::model::Line as Row;
        match self.model.picked().cloned() {
            None => {}
            Some(Row::More { group, first, .. }) => { self.model.open([group], Some(first)); self.moved = true; self.picked(cx) }
            Some(Row::Off { groups, first, .. }) => { self.model.open(groups, first); self.moved = true; self.picked(cx) }
            Some(Row::Entry(e)) => {
                match &e.what {
                    What::Price(_) | What::Item(_) => if self.picked_item().is_some_and(|i| i.checks) { self.check(None, cx) } else { self.trade(cx) },
                    What::Card(c) => { self.remember(&e, cx); if let Some(a) = c.actions.first() { self.act(&a.does.clone(), cx) } }
                    What::Do(d) => { self.remember(&e, cx); self.do_it(&d.act.clone(), cx) }
                }
            }
        }
    }
    fn do_it(&mut self, act: &Act, cx: &mut Context<Self>) {
        match act {
            Act::Tool(id) => { cx.emit(Event::Tool(*id)); self.shut(false, cx) }
            Act::Settings { page, find } => { cx.emit(Event::Settings { page: page.clone(), find: find.clone() }); self.shut(false, cx) }
            Act::Send(what) => { self.shut(true, cx); cx.emit(Event::Send(what.clone())) }
            Act::Updates => { cx.emit(Event::Updates); self.shut(false, cx) }
            Act::Size(by) => cx.emit(Event::Size(*by)),
            Act::Report => { cx.emit(Event::Report); self.shut(false, cx) }
            Act::Discord => { cx.emit(Event::Discord); self.shut(false, cx) }
            Act::Again(q) => self.type_in(&q.clone(), None, cx),
        }
    }
    /// A card's button.
    pub(crate) fn act(&mut self, does: &Does, cx: &mut Context<Self>) {
        match does {
            Does::Url(url) => self.page(Some(url), cx),
            Does::Copy(text) => { cx.write_to_clipboard(ClipboardItem::new_string(text.clone())); self.say(format!("Copied {text}"), cx) }
            Does::Search(q) => self.type_in(&q.clone(), Some(Want::Answer), cx),
            Does::Trade(beast) => self.trade_beast(&beast.clone(), cx),
            Does::Tool(kind) => cx.emit(Event::Kind(kind.clone())),
            Does::Open { tool, id } => {
                let placed = self.given.as_ref().is_some_and(|g| !g.settings.widget(tool).is_null());
                if !placed { return self.say("Place that window from the dock first.", cx) }
                cx.emit(Event::Open { tool: tool.clone(), id: id.clone() });
                self.shut(false, cx)
            }
            Does::PriceCheck(text) => { cx.emit(Event::CheckText(text.clone())); self.shut(false, cx) }
            Does::CheckItem { name, namespace } => {
                let info = self.given.as_ref().and_then(|g| g.data().items_by_ref(crate::detail::space(namespace)?, name)?.first().cloned());
                match info { Some(i) => self.check_made(move |data| made(data, &i, None), None, cx), None => self.say(NO_CHECK, cx) }
            }
            Does::Stash(name) => if let Some(t) = ties(cx) { t.stash(name) },
        }
    }
    /// None: there is no league to search in.
    fn page(&self, url: Option<&str>, cx: &mut Context<Self>) {
        let Some(url) = url else { return self.say(NO_LEAGUE, cx) };
        let url = url.to_owned();
        match ties(cx).filter(|_| url.contains("/trade")) { Some(t) => t.trade(&url, cx), None => woke_ui::open_link(&url, cx) }
    }

    // ---- an item ----

    /// `at`: where it was clicked, in the window's own pixels.
    pub(crate) fn check(&mut self, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let Some(e) = self.model.entry().cloned() else { return };
        self.remember(&e, cx);
        if let What::Card(c) = &e.what { return if let Some(a) = c.actions.first() { self.act(&a.does.clone(), cx) } }
        if let Some(text) = self.viscera(&e) { cx.emit(Event::CheckText(text)); return self.shut(false, cx) }
        let Some(info) = self.picked_item().and_then(|i| i.info) else { return self.say(NO_CHECK, cx) };
        // One price: that version is meant.
        let variant = match &e.what { What::Price(p) if p.prices.len() == 1 && !p.prices[0].variant.is_empty() => Some(p.prices[0].variant.to_string()), _ => None };
        self.check_made(move |data| made(data, &info, variant.as_deref()), at, cx);
    }
    fn check_made(&mut self, make: impl FnOnce(&GameData) -> Option<ParsedItem> + Send + 'static, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let Some(data) = self.given.as_ref().map(|g| g.data().clone()) else { return };
        // From the keys there's no mouse: near the top of the game.
        let at = at.unwrap_or(point(self.screen.width / 2., px(100.)));
        let item = cx.background_executor().spawn(async move { make(&data) });
        self.checking = Some(cx.spawn(async move |this, cx| {
            let item = item.await;
            let _ = this.update(cx, |b, cx| match (item, ties(cx)) {
                (Some(i), Some(t)) => { t.check(i, at, cx); b.shut(false, cx) }
                _ => b.say(NO_CHECK, cx),
            });
        }));
    }
    pub(crate) fn trade(&mut self, cx: &mut Context<Self>) {
        let (Some(g), Some(e), Some(it)) = (self.given.clone(), self.model.entry().cloned(), self.picked_item()) else { return };
        self.remember(&e, cx);
        if let Some(c) = self.card_item() { return self.page(c.trade.clone().as_deref(), cx) }
        if g.league.is_empty() { return self.page(None, cx) }
        let url = match &it.info {
            Some(i) => item_url(&g.client, g.data(), &g.league, i, it.foul, g.everyone),
            None => named_url(&g, &it.name),
        };
        self.page(Some(&url), cx);
    }
    /// Captured beasts are on trade by their name as the item's type.
    pub(crate) fn trade_beast(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(g) = self.given.clone() else { return };
        let url = (!g.league.is_empty()).then(|| named_url(&g, name));
        self.page(url.as_deref(), cx)
    }
    pub(crate) fn wiki(&mut self, cx: &mut Context<Self>) {
        let (Some(g), Some(e)) = (self.given.clone(), self.model.entry().cloned()) else { return };
        self.remember(&e, cx);
        if let Some(c) = self.card_item() { return woke_ui::open_link(&c.wiki.clone(), cx) }
        let Some(info) = self.picked_item().and_then(|i| i.info) else { return };
        let rarity = match info.namespace { Namespace::Unique => "Unique", Namespace::Gem => "Gem", Namespace::DivinationCard => "Divination Card", _ => "Normal" };
        match ties(cx) { Some(t) => t.wiki(&format!("Rarity: {rarity}\n{}", info.ref_name), cx), None => woke_ui::open_link(&wiki_url(g.poe2(), &info.ref_name), cx) }
    }
    pub(crate) fn database(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.model.entry().cloned() else { return };
        self.remember(&e, cx);
        let url = match self.card_item() { Some(c) => c.db.clone(), None => match e.item() { Some((_, name)) => format!("https://poedb.tw/us/{}", woke_net::js::encode_uri_component(&name.replace(' ', "_").replace('\'', ""))), None => return } };
        woke_ui::open_link(&url, cx)
    }
    pub(crate) fn stash(&mut self, cx: &mut Context<Self>) { if let (Some(it), Some(t)) = (self.picked_item(), ties(cx)) { t.stash(&it.name) } }
    pub(crate) fn copy_name(&mut self, cx: &mut Context<Self>) {
        let Some(it) = self.picked_item() else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(it.name.clone()));
        self.say(format!("Copied \"{}\"", it.name), cx)
    }
    pub(crate) fn craft(&mut self, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        if self.craft_key().is_none() { return }
        let Some(info) = self.picked_item().and_then(|i| i.info) else { return };
        cx.emit(Event::Craft { info, at: at.unwrap_or(point(self.screen.width / 2., px(100.))) })
    }

    // ---- what is kept: Saved, Recent and the pins ----

    pub(crate) fn edit(&self, f: impl Fn(&mut Lines) + 'static, cx: &mut Context<Self>) {
        let Some(poe2) = self.given.as_ref().map(|g| g.poe2()) else { return };
        cx.emit(Event::Keep(Rc::new(move |entry| { let mut l = Lines::read(entry, poe2); f(&mut l); l.write(entry, poe2) })));
    }
    pub(crate) fn lines(&self) -> Lines { self.given.as_ref().map(|g| Lines::read(g.entry(), g.poe2())).unwrap_or_default() }
    /// An item that was opened goes on top of Recent.
    pub(crate) fn remember(&self, e: &Entry, cx: &mut Context<Self>) {
        let Some(line) = Line::of(e, self.model.poe2) else { return };
        if self.lines().looked_up(&line) { self.edit(move |l| { l.looked_up(&line); }, cx) }
    }
    pub(crate) fn save(&mut self, e: &Entry, cx: &mut Context<Self>) {
        let (Some(line), saved) = (e.line.clone(), e.saved) else { return };
        self.edit(move |l| if saved { l.unsave(&line) } else { l.save(&line) }, cx);
    }
    pub(crate) fn remove(&mut self, cx: &mut Context<Self>) { if let Some(e) = self.model.entry().cloned() { self.remove_line(&e, cx) } }
    pub(crate) fn remove_line(&mut self, e: &Entry, cx: &mut Context<Self>) {
        let Some(line) = e.line.clone() else { return };
        // The row that takes its place is picked.
        if self.model.entry().is_some_and(|p| p.id == e.id) { self.model.want = self.model.next_to(&e.id).map(Want::Id) }
        self.edit(move |l| l.drop(&line), cx);
    }
    /// The first price of the picked item.
    pub(crate) fn to_pin(&self) -> Option<Item> {
        let e = self.model.entry()?;
        match &e.what { What::Price(p) => p.prices.first().cloned(), _ => self.detail.as_ref().filter(|d| d.id == e.id)?.lines.first().map(|l| l.item.clone()) }
    }
    pub(crate) fn pin(&mut self, i: &Item, cx: &mut Context<Self>) {
        let pin = pin_of(i);
        self.edit(move |l| l.pin(pin.clone()), cx)
    }
    pub(crate) fn unpin_all(&mut self, cx: &mut Context<Self>) { self.edit(|l| l.pins.clear(), cx) }

    pub(crate) fn watch(&mut self, i: &Item, to: bool, cx: &mut Context<Self>) {
        let Some(t) = ties(cx) else { return };
        let undo = t.watch(&i.kind, &i.name, &i.variant, to, cx);
        let words = if to { format!("Watching {} in Market", i.name) } else { format!("Stopped watching {}", i.name) };
        cx.emit(Event::Say(words.into(), Some(on(move |(), _, cx| undo(cx)))))
    }
}
pub(crate) fn watched(i: &Item, cx: &gpui::App) -> Option<bool> { ties(cx)?.watched(&i.kind, &i.name, &i.variant) }
pub(crate) fn pin_of(i: &Item) -> Pin { Pin { kind: i.kind.to_string(), name: i.name.to_string(), variant: i.variant.to_string() } }
/// A PoE 2 item card is price checked when that is what Enter does.
pub(crate) fn checks(c: &Card) -> bool { matches!(c.actions.first().map(|a| &a.does), Some(Does::CheckItem { .. })) }
/// For what the game's data has no record of.
fn named_url(g: &Given, name: &str) -> String {
    let status = if g.everyone { "available" } else { "securable" };
    let body = serde_json::json!({ "query": { "status": { "option": status }, "type": name, "stats": [{ "type": "and", "filters": [] }] }, "sort": { "price": "asc" } });
    woke_net::client::trade_link(&g.client.options(), &g.league, &body, None)
}
/// Gear or a jewel, or a unique on one.
fn crafts(data: &GameData, info: &BaseType) -> bool {
    const NO_LIST: [&str; 6] = ["Large Cluster Jewel", "Medium Cluster Jewel", "Small Cluster Jewel", "Timeless Jewel", "Mycelium Core", "Assembled Eye Jewel"];
    const BOTH: [&str; 17] = ["Jewel", "Helmet", "Gloves", "Boots", "Shield", "Body Armour", "Ring", "Amulet", "Belt", "Quiver", "Sceptre", "Dagger", "Claw", "Wand", "Staff", "Warstaff", "Bow"];
    const ONE: [&str; 8] = ["Abyss Jewel", "Rune Dagger", "One-Handed Sword", "One-Handed Axe", "One-Handed Mace", "Two-Handed Sword", "Two-Handed Axe", "Two-Handed Mace"];
    const TWO: [&str; 15] = ["Buckler", "Focus", "One Hand Sword", "One Hand Axe", "One Hand Mace", "Two Hand Sword", "Two Hand Axe", "Two Hand Mace", "Crossbow", "Spear", "Flail", "Talisman", "TrapTool", "Flask", "Charm"];
    match info.namespace {
        Namespace::Unique => info.unique.as_ref().and_then(|u| data.items_by_ref(Namespace::Item, &u.base)?.first().map(|b| b.craftable.is_some())).unwrap_or(false),
        Namespace::Item => info.craftable.as_ref().is_some_and(|c| {
            let c = c.category.as_str();
            BOTH.contains(&c) || if data.is_poe2() { TWO.contains(&c) } else { ONE.contains(&c) } 
        }) && (data.is_poe2() || !NO_LIST.contains(&info.ref_name.as_str())),
        _ => false,
    }
}
