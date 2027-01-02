//! Past searches made up from a few items, to look at the list and what it shows with no trade site.
use super::{Entry, Kept, PastEvent, PastList, Whole, item_words, mods_line, rarity, write};
use crate::docs::Shelf;
use crate::listings::now_ms;
use crate::{Kit, Market, Panel};
use gpui::{Context, Entity, Subscription, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use woke_net::trade::listing::{Listing, SearchResult};
use woke_net::{Client, ClientOptions};
use woke_price::saved_search::propose_name;
use woke_price::{Check, Options, create_presets};

/// Kept in memory, as files are.
pub fn shelf() -> Shelf {
    let files: Mutex<HashMap<String, Value>> = Mutex::default();
    Arc::new(move |op, args| {
        let mut files = files.lock().unwrap_or_else(|e| e.into_inner());
        let name = format!("{}/{}", args["collection"], args["key"]);
        match op {
            "doc-get" | "doc-get-strict" => Some(files.get(&name).cloned().unwrap_or_default()),
            "doc-put" => { files.insert(name, args["value"].clone()); Some(json!(true)) }
            _ => None,
        }
    })
}
struct Nobody;
impl woke_net::http::Transport for Nobody {
    fn send(&self, _: &woke_net::http::Request) -> Result<woke_net::http::Response, String> { Err("Nobody is asked here.".into()) }
}
struct Now(std::time::Instant);
impl woke_net::client::Clock for Now {
    fn now(&self) -> f64 { self.0.elapsed().as_secs_f64() * 1000. }
    fn wall(&self) -> f64 { now_ms() }
    fn sleep(&self, ms: f64) { std::thread::sleep(std::time::Duration::from_secs_f64(ms / 1000.)) }
}
/// Nobody answers: only what was kept can be shown.
pub fn market(kit: &Kit, kept: &std::path::Path, data: &std::path::Path) -> Market {
    let client = Client::with(ClientOptions { poe2: kit.data.is_poe2(), ..Default::default() }, Box::new(Nobody), Box::new(Now(std::time::Instant::now())));
    let prices = woke_net::prices::store::Prices::new(&client, kept.into(), data.into(), || {});
    Market { client, prices: Arc::new(prices) }
}
/// Checks of these items, each searched some time before the next.
pub fn fill(kit: &Kit, shelf: &Shelf, texts: &[String]) {
    for (i, text) in texts.iter().enumerate() {
        let item = Arc::new(woke_core::parse(&kit.data, text).expect("a sample item"));
        let presets = create_presets(&kit.data, &kit.tables, &item, &Options::new("Standard")).expect("its searches");
        let p = presets.presets.iter().find(|p| p.id == presets.active).expect("the one that opens");
        let ts = now_ms() - [9., 47., 1300., 1420., 4400., 4500.][(texts.len() - 1 - i) % 6] * 60_000.;
        let listings: Vec<Listing> = (0..9).map(|n| Listing {
            id: format!("s{i}-{n}"), price_amount: f64::from(12 + 2 * n + 5 * i as i32), price_currency: "divine".into(), account_name: format!("Seller{n}#1234"), ign: format!("Seller{n}"), has_note: true, has_fee: n % 3 == 0,
            account_status: woke_net::trade::listing::AccountStatus::Online, indexed_at: Some(woke_base::time::iso((ts - f64::from(n * n + 1) * 3_000_000.) as i64)), listed_item: Arc::new(json!({ "ilvl": 84, "identified": true })),
            // Each of their tags once.
            corrupted: Some(n == 4), fractured: matches!(n, 1 | 3 | 4), desecrated: kit.data.is_poe2() && matches!(n, 2..=4), sanctified: kit.data.is_poe2() && n == 5, ..Default::default()
        }).collect();
        let entry = Entry { slot: 0, key: format!("sample-{i}"), ts, league: "Standard".into(), name: propose_name(&item, &[], p.filters.map_tier), ref_name: item.info.ref_name.clone(), rarity: rarity(&item).into(), mods: mods_line(p), price: Some(format!("{} div", 13 + 5 * i)) };
        let whole = Whole { runes: 0, picked: vec![], key: entry.key.clone(), ts, item: item_words(&item), filters: Kept::of(p), found: SearchResult { total: 9., ..Default::default() }, listings };
        write(shelf, kit.data.is_poe2(), entry, whole).expect("kept");
    }
}

/// The window with the list open beside it, as the app has them.
pub struct Beside { kit: Arc<Kit>, shelf: Shelf, market: Market, settled: Entity<Panel>, shown: Entity<Panel>, pub list: Entity<PastList>, _heard: Vec<Subscription> }
impl Beside {
    pub fn new(kit: Arc<Kit>, check: Check, shelf: Shelf, market: Market, window: &mut Window, cx: &mut Context<Self>) -> Beside {
        let list = cx.new(|cx| PastList::new(kit.clone(), shelf.clone(), window, cx));
        let heard = cx.subscribe(&list, |this, _, e: &PastEvent, cx| {
            match e {
                PastEvent::Show(p) => this.shown = this.of(p, true, cx),
                PastEvent::Pick(p) => { this.settled = this.of(p, false, cx); this.shown = this.settled.clone() }
                PastEvent::Leave | PastEvent::Close => this.shown = this.settled.clone(),
            }
            cx.notify();
        });
        let panel = Self::panel(&kit, &shelf, &market, check, cx);
        Beside { kit, shelf, market, settled: panel.clone(), shown: panel, list, _heard: vec![heard] }
    }
    fn panel(kit: &Arc<Kit>, shelf: &Shelf, market: &Market, check: Check, cx: &mut Context<Self>) -> Entity<Panel> {
        cx.new(|cx| { let mut p = Panel::new(kit.clone(), check, "Standard".into(), cx).with_docs(shelf.clone(), false).with_market(market.clone()); p.past_open(true, cx); p })
    }
    /// A window with that one put back.
    pub fn opened(kit: &Arc<Kit>, shelf: &Shelf, market: &Market, past: &super::Past, cx: &mut Context<impl Sized + 'static>) -> Entity<Panel> {
        let panel = cx.new(|cx| Panel::new(kit.clone(), past.check.clone(), "Standard".into(), cx).with_docs(shelf.clone(), false).with_market(market.clone()));
        panel.update(cx, |p, cx| p.put_past(past, false, cx));
        panel
    }
    fn of(&self, past: &super::Past, preview: bool, cx: &mut Context<Self>) -> Entity<Panel> {
        let panel = Self::panel(&self.kit, &self.shelf, &self.market, past.check.clone(), cx);
        panel.update(cx, |p, cx| p.put_past(past, preview, cx));
        panel
    }
    /// For a picture, with nothing to wait for: `point 1` or `pick 1`, by its place in the list.
    pub fn step_now(&mut self, step: &str, cx: &mut Context<Self>) {
        let mut all = super::read_all(&self.shelf, self.kit.data.is_poe2());
        all.reverse();
        let (what, n) = step.split_once(' ').unwrap_or(("", ""));
        let one = n.parse::<usize>().ok().and_then(|n| all.get(n).cloned()).and_then(|e| super::read_one(&self.kit, &self.shelf, e));
        let ts = one.as_ref().map(|p| p.entry.ts).filter(|_| what == "pick");
        self.list.update(cx, |l, _| l.stands(all, ts));
        if let Some(p) = one { self.shown = self.of(&p, what != "pick", cx) }
        cx.notify();
    }
}
impl Render for Beside {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().items_start().child(div().flex_none().w(px(crate::WIDTH)).h_full().child(self.shown.clone())).child(self.list.clone())
    }
}
