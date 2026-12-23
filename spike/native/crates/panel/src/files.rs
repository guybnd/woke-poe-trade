//! Data files some items need, each read once off the window's thread.
use super::item_tip::data_file;
use super::patch_marks::Patches;
use gpui::{AppContext as _, Context};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::sync::OnceLock;
use woke_net::prices::cards::{CardDrops, CardText};
use woke_net::prices::imbue::{ImbuedStore, SoulData};
use woke_net::prices::special::VisceraTable;

/// c: its kind, a: what it does, m: only in Mirage areas.
#[derive(Deserialize)]
pub(crate) struct Corpse { pub c: String, #[serde(default)] pub a: Vec<String>, #[serde(default)] pub m: u8 }
#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct Augment { pub stats: Vec<String>, pub bonded: Vec<String> }
#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct Stackable { pub stats: Vec<String>, pub text: Option<String>, pub help: Option<String>, pub augment: Option<Augment> }
#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct GemText { pub tags: Vec<String>, pub text: Option<String> }
#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct Poe2Texts { pub gems: HashMap<String, GemText>, pub stackables: HashMap<String, Stackable> }

pub(crate) struct Lazy<T: 'static> { path: &'static str, read: OnceLock<Option<T>> }
impl<T: DeserializeOwned + Send + Sync> Lazy<T> {
    const fn of(path: &'static str) -> Lazy<T> { Lazy { path, read: OnceLock::new() } }
    pub fn get(&self) -> Option<&T> { self.read.get()?.as_ref() }
    /// Reads it if it wasn't, and calls `then` once it's there.
    pub fn want<E: 'static>(&'static self, cx: &mut Context<E>, then: impl FnOnce(&mut E, &mut Context<E>) + 'static) {
        if self.read.get().is_some() { return then_now(cx, then) }
        let done = cx.background_spawn(async move { self.read.get_or_init(|| serde_json::from_str(&data_file(self.path)?).ok()); });
        cx.spawn(async move |this, cx| {
            done.await;
            let _ = this.update(cx, |this, cx| { then(this, cx); cx.notify() });
        }).detach();
    }
}
/// After the caller is done with itself.
fn then_now<E: 'static>(cx: &mut Context<E>, then: impl FnOnce(&mut E, &mut Context<E>) + 'static) {
    cx.spawn(async move |this, cx| { let _ = this.update(cx, |this, cx| { then(this, cx); cx.notify() }); }).detach();
}

pub(crate) static VISCERA: Lazy<VisceraTable> = Lazy::of("league/viscera.json");
pub(crate) static DROPS: Lazy<CardDrops> = Lazy::of("card-drops.json");
/// What each card's full set gives (it holds other items' texts too).
pub(crate) static CARDS: Lazy<HashMap<String, CardText>> = Lazy::of("tips/items.json");
pub(crate) static PATCHES: Lazy<Patches> = Lazy::of("league/patches.json");
/// The monster each corpse item raises.
pub(crate) static CORPSES: Lazy<HashMap<String, Corpse>> = Lazy::of("tips/corpses.json");
/// PoE 2's stackables and gems, by name.
pub(crate) static POE2_TEXTS: Lazy<Poe2Texts> = Lazy::of("poe2/item-text.json");
pub(crate) static SOUL_CORES: Lazy<SoulData> = Lazy::of("soul-cores.json");
/// The uniques' lines the trade site has no stat for, each game's own.
#[derive(serde::Deserialize)]
pub(crate) struct NoTrade { pub lines: std::collections::HashSet<String> }
pub(crate) static NO_TRADE: Lazy<NoTrade> = Lazy::of("unique-no-trade.json");
pub(crate) static NO_TRADE2: Lazy<NoTrade> = Lazy::of("poe2/unique-no-trade.json");
pub(crate) static IMBUED: ImbuedStore = ImbuedStore::new();
