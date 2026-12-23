//! The quiet facts of the header: dust, High roll, Base price, and what each
//! version of a unique is worth. Worked out when the check opens or changes.
use super::Panel;
use super::cards::Special;
use super::gem_versions::Gem;
use super::ninja::coin_file;
use gpui::{AnyElement, Bounds, Context, Div, FontWeight, Pixels, Rgba, SharedString, Stateful, TextRun, Window, anchored, canvas, deferred, div, font, point, prelude::*, px};
use std::cell::Cell;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Mutex;
use woke_core::parser::item::ItemRarity;
use woke_net::js;
use woke_net::prices::book::{Query, Row};
use woke_net::prices::lookup::{is_valuable_base, query_for};
use woke_net::prices::units::{Rates, ago_phrase, display_rounding, group_amount};
use woke_net::table::insight::{Insight, SignalKind};
use woke_price::unique::{self, HighRoll, Held, Known, NinjaRow, Premium, Read, Snapshot, Tag};
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};



/// Your own searches of uniques that priced one version, kept on this PC.
pub(crate) struct Reads { file: PathBuf, list: Mutex<Vec<Read>> }
impl Reads {
    pub fn open(kept: &Path) -> Reads {
        let file = kept.join("unique-premiums.json");
        let list = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Reads { file, list: Mutex::new(list) }
    }
    fn of(&self, name: &str, league: &str) -> Vec<Read> {
        self.list.lock().map(|l| l.iter().filter(|r| r.name == name && r.league == league).cloned().collect()).unwrap_or_default()
    }
    /// The file's new text, when the read changed anything.
    fn add(&self, read: Read, now: f64) -> Option<Vec<u8>> {
        let mut list = self.list.lock().ok()?;
        unique::add_read(&mut list, read, now).then(|| serde_json::to_vec(&*list).ok())?
    }
}

/// "Disenchant" on the header: off unless switched on, as today.
#[derive(Clone, Copy, serde::Deserialize)]
pub(crate) struct DustLine { pub on: bool, #[serde(default = "usual_line")] pub line: f64 }
fn usual_line() -> f64 { 5000. }
impl DustLine {
    pub fn read(kept: &Path) -> DustLine {
        std::fs::read(kept.join("disenchant-verdict.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(DustLine { on: false, line: usual_line() })
    }
}

struct Base { price: String, coin: &'static str, title: SharedString }
struct Dust { per_chaos: f64, good: bool, title: SharedString }

/// What the header's chips say.
#[derive(Default)]
pub(crate) struct Extras {
    high: Option<HighRoll>,
    base: Option<Base>,
    dust: Option<Dust>,
    premiums: Vec<Premium>,
    premium_tip: SharedString,
    /// The version a click searched, and the item's own filters to put back.
    version: Option<(Tag, Snapshot)>,
    /// Every version shown, on more than one line.
    all_versions: bool,
    /// Which version the search on its way prices.
    asked: Option<(Tag, Option<f64>)>,
    last_read: Option<(f64, usize)>,
    pub gem: Option<Gem>,
    pub special: Special,
    /// The art of each rune line's chip.
    pub rune_art: HashMap<woke_price::RowId, String>,
    pub strips: super::strips::Strips,
    /// The chip whose card is open, and where each chip was drawn.
    pub hover: Option<&'static str>,
    pub spots: HashMap<&'static str, Rc<Cell<Bounds<Pixels>>>>,
}

// ---- small parts every strip uses ----

/// A price in the player's unit with its coin, as today's WPrice.
pub(crate) fn coined(rates: &Rates, chaos: f64, text: f32, coin: f32, poe2: bool) -> Div {
    let price = rates.price(chaos);
    let (n, unit) = price.rsplit_once(' ').unwrap_or((&price, "c"));
    div().flex().flex_none().items_center().gap(px(if coin < 15. { 2. } else { 3. })).num(px(text)).whitespace_nowrap()
        .child(group_amount(n)).child(picture(coin_file(unit, poe2), coin))
}
/// The same for a price poe.ninja may not have.
pub(crate) fn coined_or_none(rates: &Rates, chaos: Option<f64>, text: f32, coin: f32, poe2: bool) -> Div {
    chaos.map_or_else(|| div().num(px(text)).text_color(FAINT).child("—"), |c| coined(rates, c, text, coin, poe2))
}
pub(crate) fn signed(rates: &Rates, n: f64) -> String {
    woke_net::prices::gems::signed(n, |v| rates.price(v))
}
/// Green over 0, red under.
pub(crate) fn tone(n: f64) -> Rgba {
    if n > 0. { UP } else if n < 0. { DOWN } else { FAINT }
}
pub(crate) fn pill(id: &'static str) -> Stateful<Div> { pill_at(id, 1.) }
/// In the window a pill is Inter; the instant card draws it `zoom` times as big, in the card's own small caps.
pub(crate) fn pill_at(id: &'static str, zoom: f32) -> Stateful<Div> {
    let z = |v: f32| px(v * zoom);
    div().id(id).flex().flex_none().items_center().gap(z(4.)).h(z(20.)).px(z(8.)).rounded(z(10.)).border_1().border_color(LINE_STRONG)
        .map(|d| if zoom > 1. { d.label(z(11.5)) } else { d.num(SM) }).line_height(z(18.)).whitespace_nowrap().text_color(FG)
}
pub(crate) fn alpha(a: f32, colour: Rgba) -> Rgba { Rgba { a, ..colour } }

/// How wide a text is drawn.
pub(crate) fn wide(window: &Window, text: &str, family: &'static str, size: f32, weight: FontWeight) -> f32 {
    let mut face = font(family);
    face.weight = weight;
    let run = TextRun { len: text.len(), font: face, color: FG.into(), background_color: None, underline: None, strikethrough: None };
    f32::from(window.text_system().shape_line(text.to_string().into(), px(size), &[run], None).width)
}

/// A hover card's box.
pub(crate) fn card(width: f32) -> Div {
    div().w(px(width)).px(px(12.)).py(px(8.)).flex().flex_col().gap(px(6.)).bg(PANEL_SOLID).border_1().border_color(LINE_STRONG).rounded(px(2.))
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 12., 30., 0., ca(0, 0.7), false)]).num(SM).text_color(FG)
}

impl Panel {
    /// Marks where a chip was drawn, so its card can open under it.
    pub(crate) fn spot(&self, id: &'static str) -> impl IntoElement + use<> {
        let at = self.extras.spots.get(id).cloned().unwrap_or_default();
        canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().size_full()
    }
    pub(crate) fn hover_on(&mut self, id: &'static str, on: bool, cx: &mut Context<Self>) {
        if on { self.extras.hover = Some(id) } else if self.extras.hover == Some(id) { self.extras.hover = None }
        cx.notify();
    }
    /// The open chip's card, over the window.
    pub(crate) fn hover_card(&self) -> Option<AnyElement> {
        let id = self.extras.hover?;
        let body = match id { "vaal" => self.vaal_card(), "imbue" => self.extras.special.imbue_card(), _ => None }?;
        let b = self.extras.spots.get(id)?.get();
        Some(deferred(anchored().position(point(b.origin.x, b.origin.y + b.size.height + px(4.))).snap_to_window_with_margin(px(4.)).child(body)).with_priority(5).into_any_element())
    }

    /// The rows changed: only what they alone decide.
    pub(crate) fn reroll(&mut self) {
        let on = !self.data.is_poe2() && self.item.rarity == Some(ItemRarity::Unique);
        self.extras.high = if on { unique::high_roll(self.stats(), &self.item) } else { None };
        self.find_swaps();
        self.weigh();
    }
    /// The price book, the unit or your own searches changed.
    pub(crate) fn reprice(&mut self) {
        for id in ["vaal", "imbue"] { self.extras.spots.entry(id).or_default(); }
        self.extras.base = self.base_price();
        self.extras.dust = self.dust_verdict();
        self.price_versions();
        self.price_gem();
        self.price_special();
        self.price_strips();
        self.price_oils();
        self.find_swaps();
        self.weigh();
    }
    pub(crate) fn price_special(&mut self) {
        self.extras.special = self.parts.as_ref().map(|p| Special::of(&p.about, false)).unwrap_or_default();
    }
    /// Asks for the files and prices only this kind of item needs.
    pub(crate) fn load_chips(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = &self.parts { Special::load(&p.about, false, cx, |this: &mut Panel, _| this.price_special()) }
        self.load_strips(cx);
        self.load_rune_art(cx);
    }
    /// poe.ninja's row for the item, when the book is of the league searched.
    fn own_query(&self) -> Option<Query> {
        let book = self.market.as_ref()?.prices.book();
        if book.updated_at.is_none() || book.league != self.preset().filters.trade.league { return None }
        query_for(&self.item, self.data.is_poe2())
    }

    // poe.ninja prices plain bases only: no fractured, synthesised or corrupted copies.
    fn base_price(&self) -> Option<Base> {
        let it = &self.item;
        if self.data.is_poe2() || it.rarity == Some(ItemRarity::Unique) || !is_valuable_base(it) || it.is_unidentified || it.is_fractured || it.is_synthesised || it.is_corrupted {
            return None;
        }
        let q = self.own_query()?;
        let found = self.market.as_ref()?.prices.book().find(&q)?;
        let v = self.rates().auto_currency(&[found.row.chaos]);
        let one = |n| display_rounding(n, false);
        let variant = q.variant.unwrap_or_default();
        let mut parts = variant.split(", ").filter(|p| !p.is_empty());
        let what: Vec<String> = std::iter::once(it.info.ref_name.clone()).chain(parts.next().map(|l| format!("item level {l}"))).chain(parts.next().map(String::from)).collect();
        Some(Base {
            price: if v.min == v.max { one(v.min) } else { format!("{} ~ {}", one(v.min), one(v.max)) },
            coin: match v.currency { "div" => "div", "ex" => "ex", _ => "c" },
            title: format!("poe.ninja price of the base: {}. Click to search listings by base.", what.join(", ")).into(),
        })
    }
    fn dust_verdict(&self) -> Option<Dust> {
        let DustLine { on: true, line } = self.kit.dust else { return None };
        let dust = self.item.dust_equivalent.filter(|d| *d > 0.)?;
        let chaos = self.market.as_ref()?.prices.book().find(&self.own_query()?)?.row.chaos;
        if chaos <= 0. { return None }
        let (per_chaos, good) = (dust / chaos, dust / chaos >= line);
        let (amount, line, price) = (js::locale(js::round(per_chaos)), js::locale(line), format!("{} chaos on poe.ninja", js::num(chaos)));
        let title = if good {
            format!("Its dust is worth more than its price ({price}): {amount} dust per chaos, at or above your line of {line}.")
        } else {
            format!("{amount} dust per chaos at {price}, under your line of {line}: selling it is better.")
        };
        Some(Dust { per_chaos, good, title: title.into() })
    }

    fn price_versions(&mut self) {
        if self.item.rarity != Some(ItemRarity::Unique) { return }
        let Some(market) = self.market.clone() else { return };
        let (poe2, book, now) = (self.data.is_poe2(), market.prices.book(), market.client.now());
        let mut known = Known { poe2, now, item: Held::of(&self.item), reads: self.kit.reads.of(&self.item.info.ref_name, &self.preset().filters.trade.league), divine: book.divine, ..Known::default() };
        if let Some(q) = self.own_query() {
            let kept = |r: Row| NinjaRow { variant: r.variant, chaos: r.chaos };
            let row = |v: Option<&str>| book.find(&Query::new(q.ns, &q.name, v)).map(|f| kept(f.row));
            let base = unique::unlinked(q.variant.as_deref());
            known.plain = row(base.as_deref());
            if !poe2 {
                let linked = |n: u8| row(Some(&base.as_ref().map_or(format!("{n}L"), |b| format!("{b}, {n}L"))));
                (known.l6, known.l5) = (linked(6), linked(5));
                known.foulborn = book.variants(q.ns, &format!("Foulborn {}", q.name)).into_iter().map(kept).collect();
            }
            known.base = base;
        }
        let ago = |ts: f64| ago_phrase(Some(ts), now);
        let list = unique::premiums(&known, ago);
        let rates = self.rates();
        let mut tip = vec!["What each version of this unique sells for, against a plain copy (no 5 or 6 links, not corrupted, foil or Foulborn).".to_string()];
        for p in &list {
            let times = if p.times.is_some() { format!(", {} the plain price", p.times_text()) } else { String::new() };
            tip.push(format!("{} {}{times}: {}.", p.label, p.price_text(|c| rates.price(c)), p.why));
        }
        if let Some(at) = book.updated_at.filter(|_| list.iter().any(|p| p.ninja)) { tip.push(format!("poe.ninja: {} rows of this unique, loaded {}.", known.rows(), ago(at))) }
        if list.iter().any(|p| p.applies) { tip.push("Lit: what this copy is.".into()) }
        tip.push("Click one to search that version; click it again for your item's own search. A search with no mods ticked adds that version's price here.".into());
        self.extras.premium_tip = tip.join("\n").into();
        self.extras.premiums = list;
    }

    /// A version's chip: searches it, or on a second click the item's own filters.
    pub(crate) fn pick_version(&mut self, tag: Tag, cx: &mut Context<Self>) {
        let Some(p) = self.extras.premiums.iter().find(|p| p.tag == tag).cloned() else { return };
        let before = self.extras.version.take();
        let again = before.as_ref().is_some_and(|v| v.0 == tag);
        let set = self.preset_mut();
        let own = before.map_or_else(|| unique::snapshot(&set.filters, &set.stats), |v| v.1);
        unique::restore(&mut set.filters, &mut set.stats, &own);
        if !again {
            unique::apply(&p, &mut set.filters, &mut set.stats);
            self.extras.version = Some((tag, own));
        }
        self.changed(cx);
        self.search(false, false, cx);
    }
    /// A search goes out: remembers which version of the unique it prices.
    pub(crate) fn note_version(&mut self, body: &serde_json::Value) {
        self.extras.last_read = None;
        let p = self.preset();
        self.extras.asked = if self.item.rarity == Some(ItemRarity::Unique) { unique::classify(&self.data, &p.filters, &p.stats, body) } else { None };
    }
    /// Its listings are in: kept as that version's price.
    pub(crate) fn keep_read(&mut self, found: &Insight, league: &str, cx: &mut Context<Self>) {
        let (Some((tag, s)), Some(range), Some(market)) = (self.extras.asked, &found.range, self.market.clone()) else { return };
        // A price that left out divine listings isn't worth comparing against.
        if found.signals.iter().any(|s| s.kind == SignalKind::NoRate) { return }
        let (fair, n, now) = (range.fair, found.kept.len(), market.client.now());
        if self.extras.last_read.replace((fair, n)) == Some((fair, n)) { return }
        let g = self.data.is_poe2().then(|| "poe2".to_string());
        let read = Read { g, league: league.into(), name: self.item.info.ref_name.clone(), tag, s, fair, n, ts: now };
        if let Some(text) = self.kit.reads.add(read, now) {
            let file = self.kit.reads.file.clone();
            cx.background_spawn(async move {
                if let Some(dir) = file.parent() { let _ = std::fs::create_dir_all(dir); }
                let _ = std::fs::write(file, text);
            }).detach();
            self.price_versions();
        }
    }

    // ---- drawn ----

    /// At the right end of the switches' line.
    pub(crate) fn header_facts(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let x = &self.extras;
        let mut out: Vec<AnyElement> = vec![];
        if let Some(dust) = self.item.dust_equivalent.filter(|d| *d > 0.) {
            let n = js::locale(dust);
            out.push(div().id("dust").flex().flex_none().items_center().gap(px(2.)).px(px(8.)).num(MD).text_color(DIM).whitespace_nowrap()
                .child(picture("dust.png", 20.)).child(n.clone()).tooltip(tip(format!("Disenchanting: {n} Kalguuran dust"))).into_any_element());
        }
        if let Some(d) = &x.dust {
            let amount = js::locale(js::round(d.per_chaos));
            out.push(pill("dust-verdict").map(|p| if d.good {
                p.text_color(UP).bg(alpha(0.12, UP)).child(picture("dust.png", 14.)).child(format!("Disenchant · {amount} dust/c"))
            } else { p.text_color(DIM).child(format!("{amount} dust/c")) }).tooltip(tip(d.title.clone())).into_any_element());
        }
        out.extend(x.special.deck_chip(1.).map(|d| d.into_any_element()));
        out.extend(self.vaal_chip(cx));
        out.extend(x.special.imbue_chip(1.).map(|d| d.child(self.spot("imbue")).on_hover(cx.listener(|this, on: &bool, _, cx| this.hover_on("imbue", *on, cx))).into_any_element()));
        if let Some(h) = &x.high {
            out.push(pill("high-roll").text_color(GOLD_HI).border_color(GOLD_HI).bg(ACCENT_SOFT).cursor_pointer().hover(|s| s.bg(alpha(0.18, GOLD_HI)))
                .child(format!("High roll {}%", h.pct))
                .tooltip(tip(format!("This copy's lines average {}% up their ranges. poe.ninja prices an average copy.\nClick to search trade for rolls like these.", h.pct)))
                .on_click(cx.listener(|this, _, _, cx| this.search_high_roll(cx))).into_any_element());
        }
        if let Some(b) = &x.base {
            out.push(div().id("base-price").flex().flex_none().items_center().gap(px(4.)).h(px(24.)).px(px(6.)).border_1().border_color(LINE_SOFT).rounded(px(2.))
                .num(px(12.)).whitespace_nowrap().cursor_pointer().hover(|s| s.border_color(LINE).bg(c(0x29241d)))
                .child(div().text_color(DIM).child("Base")).child(div().text_size(MD).semibold().child(b.price.clone())).child(picture(coin_file(b.coin, false), 14.))
                .tooltip(tip(b.title.clone())).on_click(cx.listener(|this, _, _, cx| this.price_as_base(cx))).into_any_element());
        }
        out
    }
    pub(crate) fn search_high_roll(&mut self, cx: &mut Context<Self>) {
        let Some(high) = self.extras.high.clone() else { return };
        unique::search_high(&mut self.preset_mut().stats, &high);
        self.changed(cx);
        self.search(false, false, cx);
    }
    pub(crate) fn show_all_versions(&mut self, cx: &mut Context<Self>) {
        self.extras.all_versions = !self.extras.all_versions;
        cx.notify();
    }

    /// "Worth vs plain": one line of versions, the lit one first, the rest behind "+N".
    pub(crate) fn versions_line(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        const GAP: f32 = 4.;
        let x = &self.extras;
        if x.premiums.is_empty() { return None }
        let (rates, poe2, active) = (self.rates(), self.data.is_poe2(), x.version.as_ref().map(|v| v.0));
        let lit = |p: &Premium| active.map_or(p.applies, |a| a == p.tag);
        let mut ordered: Vec<&Premium> = x.premiums.iter().collect();
        if let Some(i) = ordered.iter().position(|p| lit(p)) { let first = ordered.remove(i); ordered.insert(0, first); }
        let is_range = |p: &Premium| rates.price(p.price.0) != rates.price(p.price.1);
        let price_wide = |c: f64| {
            let t = rates.price(c);
            wide(window, &group_amount(t.rsplit_once(' ').map_or(&t, |t| t.0)), NUM, 12., FontWeight::SEMIBOLD) + 16.
        };
        let body = |t: &str, size: f32| wide(window, t, LABEL, size, FontWeight::NORMAL);
        let widths: Vec<f32> = ordered.iter().map(|p| {
            let range = if is_range(p) { price_wide(p.price.1) + 2. * 2. + body("–", 12.) } else { 0. };
            let times = p.times_text();
            16. + body(&p.label, 12.5) + 3. + price_wide(p.price.0) + range + if times.is_empty() { 0. } else { 3. + body(&times, 12.5) }
        }).collect();
        let head = wide(window, "Worth vs plain", LABEL, 12., FontWeight::NORMAL) + 2. + GAP;
        let all = head + widths.iter().map(|w| w + GAP).sum::<f32>() - GAP;
        let room = self.frame.inner();
        let fit = if all <= room { widths.len() } else {
            let more = 32. + GAP;
            let (mut used, mut k) = (head, 0);
            while k < widths.len() && used + widths[k] + more <= room { used += widths[k] + GAP; k += 1 }
            k.max(1)
        };
        let open = x.all_versions;
        let shown = if open { ordered.len() } else { fit };
        let f = &self.preset().filters;
        let chip = |id: SharedString| div().id(id).flex().flex_none().items_center().gap(px(3.)).px(px(7.)).py(px(1.)).border_1().border_color(CHIP_LINE).rounded(px(2.)).bg(CHIP_GROUND)
            .whitespace_nowrap();
        let chips: Vec<AnyElement> = ordered[..shown].iter().map(|p| {
            let (tag, can) = (p.tag, unique::can_search(p, f, self.stats()));
            let price = |c: f64| coined(&rates, c, 12., 14., poe2);
            chip(format!("version-{tag:?}").into()).when(lit(p), |d| d.border_color(GOLD).bg(CHIP_ON))
                .child(p.label.clone())
                .child(div().flex().items_center().gap(px(2.)).text_color(GOLD).semibold().child(price(p.price.0))
                    .when(is_range(p), |d| d.child("–").child(price(p.price.1))))
                .when(p.times.is_some(), |d| d.child(div().text_color(DIM).child(p.times_text())))
                .when(can, |d| d.cursor_pointer().when(!lit(p), |d| d.hover(|s| s.border_color(FRAME_HI))).on_click(cx.listener(move |this, _, _, cx| this.pick_version(tag, cx))))
                .into_any_element()
        }).collect();
        let more = (open || shown < ordered.len()).then(|| chip("version-more".into()).cursor_pointer().text_color(DIM).hover(|s| s.border_color(FRAME_HI))
            .child(if open { "Less".to_string() } else { format!("+{}", ordered.len() - shown) })
            .tooltip(tip(if open { "Back to one line" } else { "Show all versions" }))
            .on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.show_all_versions(cx) })));
        Some(div().id("versions").flex().when(open, |d| d.flex_wrap()).when(!open, |d| d.overflow_hidden()).items_center().gap(px(GAP)).label(px(12.5)).text_color(FG)
            .tooltip(tip(x.premium_tip.clone()))
            .child(div().flex_none().mr(px(2.)).label(px(12.)).text_color(DIM).child("Worth vs plain")).children(chips).children(more).into_any_element())
    }
}

/// Which strips are folded, kept. Each starts open.
pub(crate) struct Folds { file: PathBuf, shut: Mutex<BTreeSet<String>> }
impl Folds {
    pub fn open(kept: &Path) -> Folds {
        let file = kept.join("folded.json");
        let shut = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Folds { file, shut: Mutex::new(shut) }
    }
    pub fn is_open(&self, id: &str) -> bool { self.shut.lock().is_ok_and(|s| !s.contains(id)) }
    pub fn toggle(&self, id: &str) {
        let Ok(mut shut) = self.shut.lock() else { return };
        if !shut.remove(id) { shut.insert(id.into()); }
        if let Some(dir) = self.file.parent() { let _ = std::fs::create_dir_all(dir); }
        let _ = serde_json::to_vec(&*shut).map(|b| std::fs::write(&self.file, b));
    }
}

impl Panel {
    /// For drawing off screen: `version=6-link`, `versions`, `high`, `gem=21/20c` (`gem=V20/20` for the
    /// Vaal form), `fold=gem-versions`, `hover=vaal`, `tier=2` (a Viscera's), `temple`.
    pub(crate) fn chip_step(&mut self, what: &str, text: &str, cx: &mut Context<Self>) -> bool {
        match what {
            "version" => if let Some(tag) = self.extras.premiums.iter().find(|p| p.label == text).map(|p| p.tag) { self.pick_version(tag, cx) },
            "versions" => self.show_all_versions(cx),
            "high" => self.search_high_roll(cx),
            "gem" => self.search_gem(text, cx),
            "fold" => { self.kit.folds.toggle(text); cx.notify() }
            "tier" => if let Ok(i) = text.parse() { self.price_version(i, cx) },
            "temple" => self.tick_my_temple(cx),
            "hover" => if let Some(id) = self.extras.spots.keys().copied().find(|id| *id == text) { self.hover_on(id, true, cx) },
            _ => return self.swap_step(what, text, cx),
        }
        true
    }
}
