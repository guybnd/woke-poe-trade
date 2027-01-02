//! The groups beside a price check and their order (today's RelatedItems.vue).

use super::family::{Family, families_of, family_rows};
use super::made::{can_make, shown_mods};
use super::recipe::{self, is_fragment_set, is_related_group, real_drops, split_id};
use super::tables::{ABYSS, BOSS_DROPS, Conqueror, EMBLEMS, TIMELESS, conqueror_of};
use super::tips::{Tips, Vault};
use super::unique::{self, Foul, Version};
use super::re;
use crate::Client;
use crate::boss2::{self, Fight, Origin};
use crate::js;
use crate::prices::book::{PriceBook, Query, Row as PriceRow, is_runic_base};
use crate::prices::lookup::{ns_name, query_for};
use crate::prices::trust::{Category, category_of_ns, held_price};
use crate::prices::unid::Kept;
use crate::prices::units::{CurrencyValue, Rates, display_rounding};
use crate::prices::variable::is_variable;
use serde_json::json;
use std::collections::HashSet;
use std::sync::Arc;
use woke_core::GameData;
use woke_core::data::{BaseType, DropEntry, Namespace, StatGroupResolver, StatOrGroup};
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::ModifierType;
use woke_core::parser::stats::resolve_group;

/// What the list is made for.
#[derive(Clone, Copy)]
pub struct Ask<'a> {
    pub data: &'a GameData,
    pub item: &'a ParsedItem,
    pub book: &'a PriceBook,
    pub rates: Rates,
    pub tips: &'a Tips,
    /// Beside the instant card, whose Full set line says it already.
    pub no_full_stack: bool,
    /// The bases whose uniques are listed, where another type of tablet is searched than the one in hand. None: its own.
    pub bases: &'a [&'static str],
    /// The check itself has a Nightmare Map's vaults, under Worth running.
    pub has_vaults: bool,
    /// What a unique sells for unidentified.
    pub unid: &'a dyn Fn(&str) -> Kept,
}

/// A second name under a row's: the keystone an Abyss jewel gives.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub {
    pub text: &'static str,
    /// The keystone's lines and what turns into it; None when it isn't known.
    pub tip: Option<(&'static [&'static str], String)>,
}

#[derive(Clone, Debug)]
pub struct Row {
    /// Unique within its section.
    pub key: String,
    pub info: Arc<BaseType>,
    pub price: Option<CurrencyValue>,
    /// It falls unidentified and its roll sets its worth: `price` is such a copy's.
    pub unid: Option<Kept>,
    /// The checked item.
    pub own: bool,
    /// A click checks it.
    pub clickable: bool,
    /// The base itself, as a white copy.
    pub white: bool,
    pub qty: Option<f64>,
    /// The caption above the row.
    pub lead: Option<String>,
    /// How many of the checked item a full stack gives.
    pub gives: Option<f64>,
    pub tag: Option<String>,
    /// The tag is a plain note, not a warning.
    pub plain_tag: bool,
    pub tag_tip: Option<String>,
    /// The tag is a lineage gem's chance from here: its hover says what raises it.
    pub from: Option<Origin>,
    pub sub: Option<Sub>,
    /// Its mods, under its name.
    pub lines: Vec<String>,
}

/// Under a section: "Parts 130 c + 1 unpriced", "Makes 5 div".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SumLine {
    pub label: &'static str,
    pub value: String,
    pub missing: usize,
    pub makes: Option<String>,
    pub gain: Option<String>,
}

/// A line under a boss's drops: "Average loot per kill 1.2 div", with how it came about on hover.
#[derive(Clone, Debug, PartialEq)]
pub struct Total { pub label: String, pub value: String, pub tip: Option<String> }

#[derive(Clone, Debug, Default)]
pub struct Section {
    pub key: String,
    pub title: String,
    pub family: bool,
    pub rows: Vec<Row>,
    pub sum: Option<SumLine>,
    pub totals: Vec<Total>,
    pub note: Option<String>,
    pub foul: Vec<Foul>,
    pub vest: Vec<Vec<String>>,
    pub versions: Vec<Version>,
    /// Rows shown until "N more".
    pub cap: Option<usize>,
}

/// A Timeless jewel's conqueror and the keystone it gives.
#[derive(Clone, Debug, PartialEq)]
pub struct Keystone {
    pub id: &'static str,
    pub name: &'static str,
    pub by: &'static str,
    pub lines: &'static [&'static str],
    pub own: bool,
}

/// How rare a drop a unique is, 0 the rarest.
#[derive(Clone, Debug, PartialEq)]
pub struct DropTier {
    pub tier: u8,
    pub word: &'static str,
    /// Where it stands among its base's uniques.
    pub on_base: Option<String>,
    pub foulborn: bool,
}

#[derive(Clone, Debug, Default)]
pub struct List {
    pub sections: Vec<Section>,
    pub keystones: Vec<Keystone>,
    pub tier: Option<DropTier>,
    pub error: Option<String>,
}

const FAMILY_ROWS: usize = 6;
const FOUL_ROWS: usize = 3;
const ALSO: &str = "Also Drops";
/// A unique's own groups: they open or fold as the player last left them.
pub const KEPT_FOLDS: [&str; 5] = ["versions", "foulborn", "vestigial", "vestigial-from", "chance-it"];

/// "3.5", "1 / 12", "2–5", as today's side list writes a price.
pub fn price_text(p: &CurrencyValue) -> String {
    // "0.9", not "1 / 1.1".
    let one = |v: f64| display_rounding(v, v.abs() < 0.5);
    if p.min == p.max { one(p.min) } else { format!("{}–{}", one(p.min), one(p.max)) }
}
fn with_unit(p: &CurrencyValue) -> String {
    format!("{} {}", price_text(p), if p.currency == "chaos" { "c" } else { p.currency })
}
pub fn ratio_text(r: f64) -> String {
    js::num(if r >= 10.0 { js::round(r) } else { js::round(r * 10.0) / 10.0 })
}

/// The first `n` and the checked item's own.
fn head_and_own<T>(all: &[T], n: usize, own: impl Fn(&T) -> bool) -> Vec<&T> {
    match all.iter().position(own) {
        Some(at) if at >= n => all[..n - 1].iter().chain([&all[at]]).collect(),
        _ => all.iter().take(n).collect(),
    }
}

/// A unique's versions have one unidentified price, so one row.
fn one_each(rows: &mut Vec<Row>) {
    let mut had = HashSet::new();
    rows.retain(|r| r.unid.is_none() || had.insert(r.info.ref_name.clone()));
}

impl Section {
    fn new(key: impl Into<String>, title: impl Into<String>, rows: Vec<Row>) -> Section {
        Section { key: key.into(), title: title.into(), rows, ..Section::default() }
    }
    /// Uniques that fall unidentified, those in sight first. What else drops stands behind "N more" and waits for it.
    pub fn rolled(&self, all: bool) -> Vec<&str> {
        let cut = if all { self.rows.len() } else { self.rows.iter().position(|r| r.lead.as_deref() == Some(ALSO)).unwrap_or(self.rows.len()) };
        let mut names = vec![];
        for r in self.shown_rows(all).into_iter().chain(&self.rows[..cut]).filter(|r| r.unid.is_some()) { if !names.contains(&r.info.ref_name.as_str()) { names.push(&r.info.ref_name) } }
        names
    }
    /// The rows before "N more". `all`: the player asked for the rest.
    pub fn shown_rows(&self, all: bool) -> Vec<&Row> {
        if all {
            return self.rows.iter().collect();
        }
        let cut = self.rows.iter().position(|r| r.lead.as_deref() == Some(ALSO)).unwrap_or(self.rows.len());
        let rows = &self.rows[..cut];
        if self.family && rows.len() > FAMILY_ROWS + 2 {
            return head_and_own(rows, FAMILY_ROWS, |r| r.own);
        }
        match self.cap {
            // A fold of one row would take a row's room.
            Some(cap) if rows.len() > cap + 1 => rows[..cap].iter().collect(),
            _ => rows.iter().collect(),
        }
    }
    pub fn shown_foul(&self, all: bool) -> Vec<&Foul> {
        if all || self.foul.len() <= FOUL_ROWS + 1 { self.foul.iter().collect() } else { head_and_own(&self.foul, FOUL_ROWS, |k| k.own) }
    }
    pub fn count(&self) -> usize {
        match (self.foul.len(), self.versions.len()) {
            (0, 0) if !self.vest.is_empty() => 0,
            (0, 0) => self.rows.len(),
            (0, v) => v,
            (f, _) => f,
        }
    }
    /// What matters on the heading: the set's total, else the priciest, with its coin.
    pub fn summary(&self, rates: &Rates) -> Option<(String, Option<&'static str>)> {
        if let Some(s) = &self.sum {
            return Some((format!("{} {}", s.label.to_lowercase(), s.value), None));
        }
        let top = if !self.foul.is_empty() || !self.versions.is_empty() {
            let chaos = self.foul.iter().filter_map(|k| k.chaos).chain(self.versions.iter().map(|v| v.chaos)).reduce(f64::max)?;
            rates.auto_currency(&[chaos])
        } else {
            let worth = |p: &CurrencyValue| rates.chaos_of(p);
            self.rows.iter().filter_map(|r| r.price).reduce(|a, b| if worth(&b) > worth(&a) { b } else { a })?
        };
        Some((format!("top {}", price_text(&top)), Some(top.currency)))
    }
    /// Open, the group itself says its summary: the total under it, or its first row.
    pub fn says_summary(&self, rates: &Rates) -> bool {
        let first_tops = |worth: Vec<f64>| worth.first().is_some_and(|first| worth.iter().all(|w| w <= first));
        self.sum.is_some() || first_tops(match (self.foul.is_empty(), self.versions.is_empty()) {
            (false, _) => self.foul.iter().map(|k| k.chaos.unwrap_or(-1.)).collect(),
            (_, false) => self.versions.iter().map(|v| v.chaos).collect(),
            _ => self.rows.iter().map(|r| r.price.map_or(-1., |p| rates.chaos_of(&p))).collect(),
        })
    }
}

impl Ask<'_> {
    fn first(&self, ns: Namespace, name: &str) -> Option<Arc<BaseType>> {
        self.data.items_by_ref(ns, name)?.into_iter().next()
    }
    fn auto(&self, chaos: Option<f64>) -> Option<CurrencyValue> {
        chaos.map(|c| self.rates.auto_currency(&[c]))
    }
    fn find(&self, ns: Namespace, name: &str, variant: Option<&str>) -> Option<f64> {
        self.book.find(&Query::new(ns_name(ns), name, variant)).map(|f| f.row.chaos)
    }
    /// A row's price in chaos, for sorting: unpriced last.
    fn worth(&self, r: &Row) -> f64 {
        r.price.map_or(-1.0, |p| self.rates.chaos_of(&p))
    }
    fn priciest(&self, rows: &mut [Row]) {
        rows.sort_by(|a, b| self.worth(b).total_cmp(&self.worth(a)));
    }

    fn row(&self, info: Arc<BaseType>, chaos: Option<f64>, own: bool, key: String) -> Row {
        let mut price = self.auto(chaos);
        // PoE 2: an Exalted Orb's own row in chaos, not "1 ex".
        if let (Some(p), Some(e)) = (&mut price, self.rates.exalt.filter(|e| *e > 0.0))
            && p.currency == "ex" && info.ref_name == "Exalted Orb"
        {
            *p = CurrencyValue { min: p.min * e, max: p.max * e, currency: "chaos" };
        }
        let clickable = can_make(&info, self.data.is_poe2());
        Row { key, info, price, unid: None, own, clickable, white: false, qty: None, lead: None, gives: None, tag: None, plain_tag: false, tag_tip: None, from: None, sub: None, lines: vec![] }
    }

    /// One that fell: a unique whose roll sets its worth has only its unidentified price.
    fn fallen(&self, row: Row) -> Row {
        if row.info.namespace != Namespace::Unique || !is_variable(&row.info.ref_name, self.data.is_poe2()) { return row }
        let kept = (self.unid)(&row.info.ref_name);
        Row { price: self.auto(kept.chaos()), unid: Some(kept), ..row }
    }

    /// The price of a named item: a unique's on its own base, else its cheapest
    /// that isn't linked, never a runic copy's while it has another.
    fn chaos_of(&self, info: &BaseType) -> Option<f64> {
        let (ns, name) = (info.namespace, info.ref_name.as_str());
        if ns == Namespace::Unique {
            let one_base = self.data.items_by_ref(ns, name).map_or(1, |l| l.len()) <= 1;
            let base = info.unique.as_ref().map(|u| u.base.as_str()).filter(|b| !b.is_empty() && (one_base || self.data.is_poe2()));
            if let Some(chaos) = base.and_then(|b| self.find(ns, name, Some(b))) {
                return Some(chaos);
            }
            let rows = without_runic(self.book.variants("UNIQUE", name));
            let linked = |r: &&PriceRow| re!(r"\b\dL\b").is_match(r.variant.as_deref().unwrap_or(""));
            let low = |rows: &mut dyn Iterator<Item = &PriceRow>| rows.map(|r| r.chaos).reduce(f64::min);
            if let Some(chaos) = low(&mut rows.iter().filter(|r| !linked(r))).or_else(|| low(&mut rows.iter())) {
                return Some(chaos);
            }
        }
        self.find(ns, name, None)
    }

    // ---- drop groups ----

    fn by_id(&self, id: &str) -> Option<Arc<BaseType>> {
        let (ns, name, variant) = split_id(id);
        let mut found = self.data.items_by_ref(namespace(ns)?, name)?;
        let on_base = |b: &Arc<BaseType>| b.unique.as_ref().map(|u| u.base.as_str()) == variant;
        let at = if ns == "UNIQUE" { found.iter().position(on_base).unwrap_or(0) } else { 0 };
        (at < found.len()).then(|| found.swap_remove(at))
    }
    fn price_of_id(&self, id: &str) -> Option<f64> {
        let (ns, name, variant) = split_id(id);
        self.find(namespace(ns)?, name, variant)
    }
    fn drops(&self) -> &[DropEntry] {
        self.data.item_drops()
    }

    /// A fragment set's total.
    fn set_sum(&self, g: &DropEntry) -> Option<SumLine> {
        if !is_fragment_set(g) {
            return None;
        }
        let prices: Vec<f64> = g.query.iter().filter_map(|id| self.chaos_of(&*self.by_id(id)?)).collect();
        Some(self.sum("Full Set", prices.iter().sum(), g.query.len() - prices.len(), g.query.len(), None))
    }
    fn sum(&self, label: &'static str, chaos: f64, missing: usize, count: usize, makes: Option<f64>) -> SumLine {
        let none = missing == count;
        SumLine {
            label,
            value: if none { "?".into() } else { with_unit(&self.rates.auto_currency(&[chaos])) },
            missing: if none { 0 } else { missing },
            makes: self.auto(makes).map(|p| with_unit(&p)),
            gain: None,
        }
    }

    // ---- the sections ----

    fn family(&self, f: &Family) -> Vec<Row> {
        family_rows(f, |n| self.find(Namespace::Item, n, None)).into_iter().map(|(info, chaos)| {
            let (own, key) = (info.ref_name == self.item.info.ref_name, info.ref_name.clone());
            self.row(info, chaos, own, key)
        }).collect()
    }

    /// The item's own drop group: what goes with it, and what it drops.
    fn group(&self, id: &str) -> Option<Result<(Vec<Row>, Vec<Row>, &DropEntry), String>> {
        let (at, g) = self.drops().iter().enumerate().find(|(_, g)| g.query.iter().any(|q| q == id) && is_related_group(g))?;
        let row = |q: &String, own| {
            let info = self.by_id(q).ok_or_else(|| format!("Can't find \"{q}\"."))?;
            Ok(self.row(info, self.price_of_id(q), own, q.clone()))
        };
        let read = || {
            let related = g.query.iter().map(|q| row(q, q == id)).collect::<Result<Vec<_>, String>>()?;
            // A recipe group's items are what it makes, which the recipe shows.
            let recipe = self.tips.recipes.used.contains(&at);
            let mut items = real_drops(g).filter(|_| !recipe).map(|q| row(q, false).map(|r| self.fallen(r))).collect::<Result<Vec<_>, String>>()?;
            one_each(&mut items);
            self.priciest(&mut items);
            Ok((related, items, g))
        };
        Some(read())
    }

    /// The item's family, its drop group and what it drops.
    fn others(&self, id: Option<&str>, families: &[Family]) -> Result<Vec<Section>, String> {
        let name = &self.item.info.name;
        let group = id.and_then(|id| self.group(id));
        let mut out = vec![];
        let items = if let Some(own) = families.first() {
            let rows: Vec<Vec<Row>> = families.iter().map(|f| self.family(f)).collect();
            let listed: HashSet<&str> = rows.iter().flatten().map(|r| r.info.name.as_str()).collect();
            // The drop group stays when it adds items (an essence's other tiers).
            let (mut related, mut items) = match &group {
                Some(Ok((related, items, _))) => (related.clone(), items.clone()),
                _ => (vec![], vec![]),
            };
            if related.iter().all(|r| listed.contains(r.info.name.as_str())) { related.clear() }
            related.retain(|r| !r.own);
            items.retain(|r| !listed.contains(r.info.name.as_str()));
            for (i, (f, rows)) in families.iter().zip(&rows).enumerate() {
                if i == 0 && rows.iter().all(|r| r.own) { continue }
                let key = if i == 0 { "related".into() } else { format!("family:{}", f.label) };
                out.push(Section { family: true, ..Section::new(key, if i == 0 { &own.label } else { &f.label }.as_str(), rows.clone()) });
            }
            if !related.is_empty() { out.push(Section::new("drop-related", format!("Related to {name}"), related)) }
            items
        } else if let Some(group) = group {
            let (mut related, items, g) = group?;
            // A list leaves out the checked item, but a set reads whole, with its total.
            let sum = self.set_sum(g);
            if sum.is_none() { related.retain(|r| !r.own) }
            if related.iter().any(|r| !r.own) { out.push(Section { sum, ..Section::new("related", format!("Related to {name}"), related) }) }
            items
        } else {
            vec![]
        };
        // A card doesn't drop its reward, it's turned in for it.
        let card = self.item.category == Some(ItemCategory::DivinationCard);
        if !items.is_empty() { out.push(Section::new("drops", if card { format!("{name} gives") } else { format!("Drops in {name}") }, items)) }
        Ok(out)
    }

    fn recipes(&self) -> Vec<Section> {
        let own = &self.item.info.ref_name;
        self.tips.recipes.with(own).map(|r| {
            let parts = r.resolved(own, |i| self.chaos_of(i));
            let (mut total, mut missing) = (0.0, 0);
            let mut rows: Vec<Row> = parts.iter().map(|p| {
                let price = self.chaos_of(&p.info).map(|c| c * p.qty);
                match price { Some(c) => total += c, None => missing += 1 }
                let row = self.row(p.info.clone(), price, p.info.ref_name == *own, format!("part:{}", p.info.ref_name));
                Row { qty: Some(p.qty), lead: p.label.clone(), ..row }
            }).collect();
            let makes = self.chaos_of(&r.makes);
            let made = self.row(r.makes.clone(), makes, r.makes.ref_name == *own, format!("makes:{}", r.makes.ref_name));
            rows.push(Row { lead: Some("Makes".into()), ..made });
            let title = r.title();
            Section { sum: Some(self.sum("Parts", total, missing, parts.len(), makes)), note: r.note.map(String::from), ..Section::new(format!("recipe:{title}"), title, rows) }
        }).collect()
    }

    /// The cards that give the item, each priced as a full stack.
    fn cards(&self) -> Option<Section> {
        let rows: Vec<Row> = recipe::cards_for(&self.item.info, &self.tips.items).into_iter().filter_map(|c| {
            let info = self.first(Namespace::DivinationCard, c.card)?;
            let price = self.find(Namespace::DivinationCard, c.card, None).map(|p| p * c.stack);
            let row = self.row(info, price, false, format!("card:{}", c.card));
            Some(Row { qty: Some(c.stack), gives: Some(c.gives).filter(|g| *g > 1.0), tag: c.corrupted.then(|| "corrupted".into()), ..row })
        }).collect();
        (!rows.is_empty()).then(|| Section::new("cards", "Related Cards", rows))
    }

    /// What a card's full stack gives, against the stack's price.
    fn reward(&self) -> Option<Section> {
        let info = &self.item.info;
        if info.namespace != Namespace::DivinationCard {
            return None;
        }
        let tip = self.tips.items.get(&info.ref_name)?;
        let n = tip.n.filter(|n| *n > 0.0)?;
        let r = recipe::reward_of(tip.d.as_ref()?)?;
        let given = self.first(r.ns, &r.name)?;
        let stack = self.find(info.namespace, &info.ref_name, None).map(|c| c * n);
        // A unique at a random roll, or corrupted, is an estimate.
        let worth = self.reward_price(&given.ref_name, r.ns, r.corrupted);
        let makes = worth.as_ref().map(|w| w.0 * r.gives);
        let approx = worth.as_ref().and_then(|w| w.1.clone());
        let tag = match (r.corrupted, worth.is_some(), approx.is_some()) {
            (true, true, _) => Some("corrupted, estimate"),
            (true, ..) => Some("corrupted"),
            (_, _, true) => Some("estimate"),
            _ => None,
        };
        let rows = vec![
            Row { qty: Some(n), ..self.row(info.clone(), stack, true, format!("stack:{}", info.ref_name)) },
            Row {
                qty: Some(r.gives),
                lead: Some("Gives".into()),
                tag: tag.map(String::from),
                plain_tag: !r.corrupted && approx.is_some(),
                tag_tip: approx.clone(),
                ..self.row(given, makes, false, format!("reward:{}", r.name))
            },
        ];
        let mut sum = self.sum("Stack", stack.unwrap_or(0.0), stack.is_none() as usize, 1, makes);
        sum.gain = makes.zip(stack).map(|(m, s)| {
            let gain = m - s;
            let about = if approx.is_some() { "~" } else { "" };
            format!("{about}{}{}", if gain < 0.0 { '−' } else { '+' }, with_unit(&self.rates.auto_currency(&[gain.abs()])))
        });
        Some(Section { sum: Some(sum), ..Section::new("reward", "Full Stack", rows) })
    }

    /// A card's reward in chaos, and why it's an estimate when it is one.
    fn reward_price(&self, name: &str, ns: Namespace, corrupted: bool) -> Option<(f64, Option<String>)> {
        let days = self.book.feed_days();
        // A price that looks fake counts at the usual one, or not at all.
        let trusted = |r: &PriceRow, cat| held_price(r, days, cat, self.book.poe2).map_or(Some(r.chaos), |h| h.chaos);
        if ns != Namespace::Unique {
            let row = self.book.by_name(ns_name(ns), name)?;
            return trusted(&row, category_of_ns(ns_name(ns))).filter(|c| *c > 0.0).map(|c| (c, None));
        }
        // A rolled unique is priced unidentified, which a card's isn't.
        if is_variable(name, self.book.poe2) {
            return None;
        }
        let plain = self.book.find(&Query::new("UNIQUE", name, None)).map(|f| f.row);
        let rows: Vec<(Option<String>, f64)> = plain.into_iter().chain(without_runic(self.book.variants("UNIQUE", name)))
            .filter_map(|r| Some((r.variant.clone(), trusted(&r, Category::Gear)?))).collect();
        reward_of_rows(&rows, corrupted)
    }

    /// A gem's transfigured kinds, each at the checked gem's level and quality.
    fn gem_kinds(&self, variant: Option<&str>) -> Option<Section> {
        let info = &self.item.info;
        let gem = info.gem.as_ref();
        // The Font takes no corrupted gem, and a Vaal gem has no transfigured kind.
        if info.namespace != Namespace::Gem || gem.is_some_and(|g| g.vaal == Some(true)) || self.item.is_corrupted {
            return None;
        }
        let base = if gem.is_some_and(|g| g.transfigured == Some(true)) { gem?.normal_variant.as_ref()? } else { &info.ref_name };
        let row = |i: Arc<BaseType>| {
            let price = variant.and_then(|v| self.find(Namespace::Gem, &i.ref_name, Some(v)));
            let (own, key) = (i.ref_name == info.ref_name, format!("gem:{}", i.ref_name));
            self.row(i, price, own, key)
        };
        let kind = |i: &BaseType| i.gem.as_ref().is_some_and(|g| g.transfigured == Some(true) && g.normal_variant.as_ref() == Some(base));
        let mut kinds: Vec<Row> = self.data.items(&format!("\"normalVariant\":\"{base}\""), &[]).filter(kind).map(|i| row(Arc::new(i))).collect();
        if kinds.is_empty() {
            return None;
        }
        self.priciest(&mut kinds);
        kinds.insert(0, row(self.first(Namespace::Gem, base)?));
        let priced = variant.map_or(String::new(), |v| format!("Priced as {}. ", gem_state(v)));
        let note = Some(format!("{priced}The Divine Font in the Labyrinth turns one into another."));
        Some(Section { note, ..Section::new("gem-kinds", format!("{base}, transfigured"), kinds) })
    }


    /// The uniques a gear base can be. A clean normal one is what an Orb of
    /// Chance works on: only those that drop at random on it, and how rare each is.
    fn chance_targets(&self) -> Option<Section> {
        use ItemRarity::*;
        let (item, poe2) = (self.item, self.data.is_poe2());
        let normal = item.rarity == Some(Normal);
        let tablet = poe2 && item.info.ref_name.ends_with(" Tablet");
        // A tablet asked for by its name has no rarity.
        if !(matches!(item.rarity, Some(Normal | Magic | Rare)) || tablet && item.rarity.is_none()) || item.info.namespace != Namespace::Item || (!normal && item.category == Some(ItemCategory::Map)) {
            return None;
        }
        if normal && !poe2 && self.tips.drops.is_none() {
            return None;
        }
        let chance = normal && !item.is_corrupted && !item.is_mirrored && !poe2;
        let base = &item.info.ref_name;
        let mut rows = vec![];
        let bases = if self.bases.is_empty() { vec![base.as_str()] } else { self.bases.to_vec() };
        for (base, name) in bases.iter().flat_map(|b| uniques_on(self.data, b).into_iter().map(move |n| (*b, n))) {
            // A Heist replica never drops as the base.
            if name.starts_with("Replica ") || (chance && unique::chance(&name, self.tips.drop_of(&name)).is_err()) { continue }
            let all = self.data.items_by_ref(Namespace::Unique, &name).unwrap_or_default();
            let on_base = all.iter().find(|u| u.unique.as_ref().is_some_and(|x| x.base == base));
            let Some(info) = on_base.or(all.first()) else { continue };
            let chaos = self.find(Namespace::Unique, &name, Some(base)).or_else(|| self.chaos_of(info));
            let tag = self.tips.tiers.get(&name).filter(|_| normal).map(|t| format!("T{t}"));
            let lines = if tablet { shown_mods(self.data, self.tips, info).map_or(vec![], |m| m.explicits) } else { vec![] };
            rows.push(Row { plain_tag: tag.is_some(), tag, lines, ..self.row(info.clone(), chaos, false, format!("chance:{name}")) });
        }
        if rows.is_empty() {
            return None;
        }
        self.priciest(&mut rows);
        let mut note = vec![];
        if chance { note.push("An Orb of Chance can make one of these.") }
        if rows.iter().any(|r| r.tag.is_some()) { note.push("T0 is the rarest drop, T5 the most common.") }
        // Nothing turns a magic jewel into one: the priciest few.
        let jewel = matches!(item.category, Some(ItemCategory::Jewel | ItemCategory::AbyssJewel | ItemCategory::ClusterJewel));
        let note = Some(note.join(" ")).filter(|n| !n.is_empty());
        let title = match self.bases { [] => format!("Uniques on {}", item.info.name), [one] => format!("Uniques on {one}"), _ => "Unique Tablets".into() };
        Some(Section { cap: (!normal && jewel).then_some(5), note, ..Section::new("chance", title, rows) })
    }

    /// The vault that gives the item, and its other rewards that are one item.
    fn vault(&self, v: &Vault) -> Option<Section> {
        let own = &self.item.info.ref_name;
        let mut seen = HashSet::new();
        let mut rows: Vec<Row> = v.rewards.iter().flat_map(|r| &r.items).filter(|i| seen.insert(i.name.as_str())).filter_map(|i| {
            let info = self.first(Namespace::Item, &i.name).or_else(|| self.first(Namespace::Gem, &i.name))?;
            let price = self.find(info.namespace, &i.name, i.variant.as_deref());
            Some(self.row(info, price, i.name == *own, format!("vault:{}", i.name)))
        }).collect();
        if rows.iter().all(|r| r.own) {
            return None;
        }
        self.priciest(&mut rows);
        let named = |t: &str| {
            let t = re!(r"^[\d#-]+x\s+").replace(t, "").into_owned();
            t.strip_prefix("Valuable ").map(|r| format!("valuable {r}")).unwrap_or(t)
        };
        let others: Vec<String> = v.rewards.iter().filter(|r| r.items.is_empty()).map(|r| named(&r.text)).collect();
        let mut note = "The vault offers four rewards and you take one.".to_string();
        if !others.is_empty() { note += &format!(" It can also give {}.", others.join("; ")) }
        if rows.iter().any(|r| r.info.namespace == Namespace::Gem) { note += " Gems are priced at level 1." }
        Some(Section { note: Some(note), ..Section::new(format!("vault:{}", v.id), format!("Drops from {}", v.name), rows) })
    }

    /// Each drop group that lists the item: what opens it, then what else it drops.
    fn sources(&self, id: &str, cards: bool, in_recipes: &HashSet<String>) -> Vec<Section> {
        let name = &self.item.info.name;
        let groups = self.drops().iter().enumerate()
            .filter(|(at, g)| !self.tips.recipes.used.contains(at) && real_drops(g).any(|i| i == id))
            .filter(|(_, g)| !cards || !g.query.iter().all(|q| q.starts_with("DIVINATION_CARD::")));
        groups.enumerate().filter_map(|(i, (_, g))| {
            let row = |q: &String, kind: &str| Some(self.row(self.by_id(q)?, self.price_of_id(q), false, format!("{kind}:{q}")));
            let mut rows: Vec<Row> = g.query.iter().filter_map(|q| row(q, "from")).collect();
            if rows.is_empty() || rows.iter().any(|r| r.info.name == *name) { return None }
            let mut also: Vec<Row> = real_drops(g).filter(|q| *q != id).filter_map(|q| row(q, "also")).map(|r| self.fallen(r))
                .filter(|r| r.info.name != *name && !in_recipes.contains(&r.info.name)).collect();
            one_each(&mut also);
            self.priciest(&mut also);
            if let Some(first) = also.first_mut() { first.lead = Some(ALSO.into()) }
            rows.extend(also);
            // A league mechanic one opener says goes by its name.
            let title = g.query.iter().find_map(|q| match q.as_str() {
                "ITEM::Forbidden Tome" => Some("Sanctum"),
                "ITEM::Expedition Logbook" => Some("Expedition"),
                _ => None,
            });
            Some(Section { sum: self.set_sum(g), ..Section::new(format!("from:{i}"), title.unwrap_or("Drops From"), rows) })
        }).collect()
    }

    /// The boss a unique drops from, and its other uniques.
    fn boss(&self) -> Option<Section> {
        let own = &self.item.info;
        if own.namespace != Namespace::Unique || self.data.is_poe2() {
            return None;
        }
        let (boss, uniques) = BOSS_DROPS.iter().find(|(_, u)| u.contains(&own.ref_name.as_str()))?;
        let mut rows: Vec<Row> = uniques.iter().filter_map(|n| {
            let mine = own.ref_name == *n;
            let info = if mine { own.clone() } else { self.first(Namespace::Unique, n)? };
            let chaos = self.chaos_of(&info);
            Some(self.fallen(self.row(info, chaos, mine, format!("boss:{n}"))))
        }).collect();
        self.priciest(&mut rows);
        // A long one folds like a family, the checked unique kept.
        Some(Section { family: rows.len() > FAMILY_ROWS + 2, ..Section::new("boss", format!("Drops from {boss}"), rows) })
    }

    /// PoE 2: what the boss an item opens drops, or where a unique or a lineage gem comes from and what else falls there.
    fn bosses2(&self) -> Vec<Section> {
        let own = &self.item.info;
        if !self.data.is_poe2() { return vec![] }
        match own.namespace {
            // A logbook opens far more than its last boss.
            Namespace::Item if own.ref_name != "Expedition Logbook" => boss2::opened_by(&own.ref_name).map(|f| Section { totals: self.totals(f), ..self.fight(f) }).collect(),
            Namespace::Unique => boss2::dropped_by(&own.ref_name).map(|f| self.fight(f)).collect(),
            Namespace::Gem => boss2::gem(&own.ref_name).into_iter().flat_map(|g| &g.from).filter_map(|o| if let Origin::Boss(f, _) = o { Some(self.fight(f)) } else { None }).collect(),
            _ => vec![],
        }
    }
    fn fight(&self, f: &'static Fight) -> Section {
        let gem = self.item.info.namespace == Namespace::Gem;
        let mut rows: Vec<Row> = f.all_drops().filter(|(n, _)| !gem || boss2::gem(n).is_some()).filter_map(|(n, chance)| {
            let is_gem = f.gems.contains_key(n);
            let info = if is_gem { self.first(Namespace::Gem, n) } else { self.first(Namespace::Unique, n).or_else(|| self.first(Namespace::Item, n)) }?;
            let own = info.namespace == self.item.info.namespace && info.ref_name == self.item.info.ref_name;
            Some(Row { tag: Some(chance.text(f.about)), plain_tag: true, tag_tip: Some(f.drop_basis(n)), from: is_gem.then_some(Origin::Boss(f, chance)), ..self.fallen(self.row(info, boss2::price(self.book, n), own, format!("drop:{n}"))) })
        }).collect();
        self.priciest(&mut rows);
        Section::new(format!("boss2:{}", f.id), format!("Drops from {}", f.name), rows)
    }
    /// What all of its entry costs, and what a kill gives.
    fn totals(&self, f: &Fight) -> Vec<Total> {
        let text = |chaos: f64| with_unit(&self.rates.auto_currency(&[chaos]));
        let mut out = vec![];
        let entry = f.entry.as_deref().unwrap_or_default();
        let cost = entry.iter().try_fold(0., |sum, e| Some(sum + boss2::price(self.book, &e.name)? * e.qty));
        let label = match entry { [e] if e.qty == 1. => None, [e] => Some(format!("{} of it, one fight", js::num(e.qty))), l if l.iter().all(|e| e.name.ends_with(" Fragment")) => Some("One of Each Fragment".into()), _ => Some("One of Each".into()) };
        out.extend(label.zip(cost).map(|(label, c)| Total { label, value: text(c), tip: None }));
        let loot = f.loot(|n| boss2::drop_price(self.book, n, |n| (self.unid)(n).chaos()));
        // Without the dearest of them a sum would say far too little.
        let rolled: Vec<Kept> = f.all_drops().filter(|(n, c)| c.share().is_some() && is_variable(n, true)).map(|(n, _)| (self.unid)(n)).collect();
        let value = if rolled.contains(&Kept::Asked) { "…".into() } else if rolled.contains(&Kept::Unknown) { "?".into() } else { text(loot.chaos) };
        if loot.chaos > 0. || value == "…" || value == "?" { out.push(Total { label: "Average Loot per Kill".into(), value, tip: Some(boss2::estimate(&f.basis(), !rolled.is_empty(), &loot.uncounted, &loot.unpriced)) }) }
        out
    }

    /// The five emblems that open a Timeless jewel's Domain, its own marked.
    fn emblems(&self) -> Option<Section> {
        let own = self.item.info.ref_name.as_str();
        if self.data.is_poe2() || !EMBLEMS.iter().any(|(_, j)| *j == own) {
            return None;
        }
        let rows = EMBLEMS.iter().filter_map(|(emblem, jewel)| {
            let info = self.first(Namespace::Item, emblem)?;
            let chaos = self.chaos_of(&info);
            let tag = (*jewel == own).then(|| "its own".to_string());
            Some(Row { plain_tag: tag.is_some(), tag, ..self.row(info, chaos, false, format!("emblem:{emblem}")) })
        }).collect();
        Some(Section::new("emblems", "Drops in Timeless Conflict", rows))
    }

    /// PoE 1: a unique's versions, Foulborn kinds, Vestigial mod, and whether it can be chanced.
    fn unique(&self, own_variant: Option<&str>) -> Vec<Section> {
        let (item, info) = (self.item, &self.item.info);
        let name = info.ref_name.as_str();
        if item.rarity != Some(ItemRarity::Unique) || info.namespace != Namespace::Unique || self.data.is_poe2() || self.tips.uniques.is_empty() {
            return vec![];
        }
        let mut out = vec![];
        let rows_of = |name: &str| self.book.variants("UNIQUE", name).into_iter().map(|r| (r.variant.filter(|v| !v.is_empty()), r.chaos)).collect::<Vec<_>>();
        let base = info.unique.as_ref().map(|u| u.base.as_str());
        // poe.ninja names a relic's or tincture's base by its kind.
        let one_base = match item.category {
            _ if self.data.items_by_ref(Namespace::Unique, name).is_some_and(|l| l.len() > 1) => None,
            Some(ItemCategory::SanctumRelic) => Some("Relic"),
            Some(ItemCategory::Tincture) => Some("Tincture"),
            _ => base,
        };
        let versions = unique::versions(self.tips.uniques.get(name), &rows_of(name), own_variant, one_base);
        if !versions.is_empty() { out.push(Section { versions, ..Section::new("versions", "Versions", vec![]) }) }

        let foul_name = format!("Foulborn {name}");
        let mut prices = rows_of(&foul_name);
        if prices.is_empty() { prices.extend(self.find(Namespace::Unique, &foul_name, None).map(|c| (None, c))) }
        let foul = unique::foulborn(self.tips, name, item.is_foulborn, &item.raw_text, &prices, self.chaos_of(info));
        if !foul.is_empty() { out.push(Section { foul, ..Section::new("foulborn", "Foulborn", vec![]) }) }
        let vest = unique::vestigial_of(self.tips, name);
        if !vest.is_empty() { out.push(Section { vest, ..Section::new("vestigial", "Vestigial", vec![]) }) }

        let slot = |other: &str| {
            let base = self.first(Namespace::Unique, other).and_then(|u| self.first(Namespace::Item, &u.unique.as_ref()?.base));
            let slot = base.and_then(|b| b.craftable.as_ref().map(|c| c.category.clone()));
            slot.is_none() || item.category.is_none() || slot == item.category
        };
        let from: Vec<Row> = unique::vestigial_sources(&unique::vestigial_lines(&item.raw_text), &self.tips.vestigial, name, slot).iter().filter_map(|n| {
            let info = self.first(Namespace::Unique, n)?;
            let chaos = self.chaos_of(&info);
            Some(self.row(info, chaos, false, format!("vestigial-from:{n}")))
        }).collect();
        if !from.is_empty() {
            out.push(Section::new("vestigial-from", if from.len() > 1 { "Vestigial mod from one of" } else { "Vestigial mod from" }, from));
        }
        out.extend(base.filter(|_| self.tips.drops.is_some()).and_then(|b| self.chance_it(name, b)));
        out
    }

    fn chance_it(&self, name: &str, base: &str) -> Option<Section> {
        match unique::chance(name, self.tips.drop_of(name)) {
            Err(why) => Some(Section::new("chance-it", format!("Can't be chanced: {why}"), vec![])),
            Ok(()) => {
                // A base only uniques use (Kalandra's Touch's "Ring") has no white copy.
                let info = self.first(Namespace::Item, base).filter(|b| b.icon != "%NOT_FOUND%")?;
                let chaos = self.chaos_of(&info);
                Some(Section::new("chance-it", "Chance it", vec![Row { white: true, ..self.row(info, chaos, false, format!("chance-base:{base}")) }]))
            }
        }
    }

    fn keystones(&self) -> Vec<Keystone> {
        let name = self.item.info.ref_name.as_str();
        let Some((_, list)) = TIMELESS.iter().find(|(j, _)| *j == name && !self.data.is_poe2()) else { return vec![] };
        let own = self.item.stats_by_type.iter().find_map(|s| conqueror_of(s.stat.trade.ids.0.iter().flat_map(|(_, ids)| ids)));
        list.iter().filter_map(|c| {
            let (name, lines) = c.keystone?;
            Some(Keystone { id: c.id, name, by: c.name, lines, own: own == Some(c.id) })
        }).collect()
    }

    fn tier(&self) -> Option<DropTier> {
        let (item, name) = (self.item, &self.item.info.ref_name);
        let own = *self.tips.tiers.get(name).filter(|_| item.rarity == Some(ItemRarity::Unique))?;
        let word = ["extremely rare", "very rare", "very rare", "rare", "uncommon", "common"].get(own as usize).copied().unwrap_or("unknown");
        let on_base = item.info.unique.as_ref().and_then(|u| {
            let on = uniques_on(self.data, &u.base);
            rank_on_base(own, &u.base, on.iter().filter(|n| *n != name).filter_map(|n| self.tips.tiers.get(n)).copied().collect(), on.contains(name))
        });
        Some(DropTier { tier: own, word, on_base, foulborn: item.is_foulborn })
    }

    /// Everything beside the check, in order.
    pub fn list(&self) -> List {
        let mut out = List { keystones: self.keystones(), tier: self.tier(), ..List::default() };
        if self.book.updated_at.is_none() {
            return out;
        }
        let own = &self.item.info;
        let query = query_for(self.item, self.data.is_poe2());
        let variant = query.as_ref().and_then(|q| q.variant.as_deref()).filter(|v| !v.is_empty());
        let id = query.as_ref().map(|q| variant.map_or(format!("{}::{}", q.ns, q.name), |v| format!("{}::{} // {v}", q.ns, q.name)));
        let names = |secs: &[Section]| secs.iter().flat_map(|s| &s.rows).map(|r| r.info.name.clone()).collect::<HashSet<String>>();

        let recipes = self.recipes();
        let in_recipes = names(&recipes);
        let cards = self.cards();
        let reward = self.reward();
        // What a card drops is its reward, which the Full stack group shows priced.
        let rewards = names(reward.as_slice());
        let mut others = self.others(id.as_deref(), &families_of(self.data, own)).unwrap_or_else(|e| { out.error = Some(e); vec![] });

        let mut extras = self.unique(query.as_ref().and_then(|q| q.variant.as_deref()));
        extras.extend(reward);
        extras.extend(self.gem_kinds(variant));
        extras.extend(self.chance_targets());
        extras.extend(self.emblems());
        let sources = id.as_deref().map_or(vec![], |id| self.sources(id, cards.is_some(), &in_recipes));
        extras.extend(cards);
        if !sources.is_empty() { extras.extend(sources) } else if let Some(mut boss) = self.boss() {
            // Nothing stands in both: a group the boss's drops cover goes, and the boss leaves out what other groups list.
            let falls: HashSet<&str> = boss.rows.iter().map(|r| r.info.name.as_str()).collect();
            others.retain(|s| s.key != "related" || s.sum.is_some() || !s.rows.iter().all(|r| falls.contains(r.info.name.as_str())));
            let listed = names(&others);
            boss.rows.retain(|r| r.own || !listed.contains(&r.info.name));
            extras.push(boss);
        }
        // A Nightmare Map's vaults are in its map check's Worth running.
        if own.ref_name != "Nightmare Map" || !self.has_vaults {
            // A vault doesn't repeat what the item's own group lists.
            let grouped: HashSet<&str> = others.iter().filter(|s| s.key == "related").flat_map(|s| &s.rows).filter(|r| !r.own).map(|r| r.info.name.as_str()).collect();
            let gives = |v: &&Vault| v.rewards.iter().flat_map(|r| &r.items).any(|i| i.name == own.ref_name);
            extras.extend(self.tips.vaults.iter().filter(gives).filter_map(|v| self.vault(v)).filter_map(|mut s| {
                s.rows.retain(|r| r.own || !grouped.contains(r.info.name.as_str()));
                s.rows.iter().any(|r| !r.own).then_some(s)
            }));
        }

        // A drop group that only repeats a recipe goes.
        others.retain(|s| recipes.is_empty() || !s.rows.iter().all(|r| in_recipes.contains(&r.info.name)));
        others.iter_mut().filter(|s| s.key == "drops").for_each(|s| s.rows.retain(|r| !rewards.contains(&r.info.name)));
        others.retain(|s| !s.rows.is_empty());

        let mut all = recipes;
        all.extend(extras);
        all.extend(others);
        all.extend(self.bosses2());
        let sourced = all.iter().any(|s| s.key == "boss" || ["from:", "recipe:", "vault:"].iter().any(|k| s.key.starts_with(k)));
        all.retain(|s| !(s.key == "chance-it" && s.rows.is_empty() && sourced) && !(self.no_full_stack && s.key == "reward"));
        if !self.data.is_poe2() {
            for r in all.iter_mut().flat_map(|s| &mut s.rows) {
                r.sub = ABYSS.iter().find(|(j, _)| *j == r.info.ref_name).map(|(jewel, who)| abyss_sub(jewel, who));
            }
        }
        out.sections = all;
        out
    }
}

fn abyss_sub(jewel: &str, who: &Conqueror) -> Sub {
    let tip = who.keystone.map(|(_, lines)| (lines, format!("{jewel} ({}) turns keystones in its area into this.", who.name)));
    Sub { text: who.keystone.map_or(who.name, |(n, _)| n), tip }
}

fn namespace(text: &str) -> Option<Namespace> {
    use Namespace::*;
    [DivinationCard, CapturedBeast, Unique, Item, Gem, Area, MercenaryBuild].into_iter().find(|n| n.as_str() == text)
}

/// A PoE 2 unique's runic copies go while it has another row.
pub fn without_runic(rows: Vec<PriceRow>) -> Vec<PriceRow> {
    let runic = |r: &PriceRow| r.variant.as_deref().is_some_and(|v| v.split(", ").any(is_runic_base));
    if rows.iter().all(runic) { rows } else { rows.into_iter().filter(|r| !runic(r)).collect() }
}

/// poe.ninja's gem variant in words: "20/20c".
fn gem_state(variant: &str) -> String {
    let Some(m) = re!(r"^(\d+)(?:/(\d+))?(c?)$").captures(variant) else { return variant.into() };
    let mut out = format!("level {}", &m[1]);
    if let Some(q) = m.get(2) { out += &format!(", {}% quality", q.as_str()) }
    if !m[3].is_empty() { out += ", corrupted" }
    out
}

/// A plain copy's price, else the average of its kinds: every roll is as likely.
fn reward_of_rows(rows: &[(Option<String>, f64)], corrupted: bool) -> Option<(f64, Option<String>)> {
    let name = |r: &(Option<String>, f64)| r.0.clone().unwrap_or_default();
    let priced: Vec<_> = rows.iter().filter(|r| r.1 > 0.0 && r.0.as_deref() != Some("Relic")).collect();
    let plain: Vec<_> = priced.iter().copied().filter(|r| !re!(r"\b\dL\b").is_match(&name(r))).collect();
    let usable = if plain.is_empty() { priced } else { plain };
    let mut notes = vec![];
    let own = usable.iter().find(|r| name(r).is_empty()).or(usable.first().filter(|_| usable.len() == 1));
    let chaos = match own {
        Some(r) => r.1,
        None if usable.is_empty() => return None,
        None => {
            let kinds = usable.iter().map(|r| name(r)).collect::<Vec<_>>().join("; ");
            notes.push(format!("The average of its {} kinds on poe.ninja ({kinds}): the card gives a random one", usable.len()));
            usable.iter().map(|r| r.1).sum::<f64>() / usable.len() as f64
        }
    };
    if corrupted { notes.push("Corrupted: priced as a clean copy".into()) }
    Some((chaos, Some(notes.join(". ")).filter(|n| !n.is_empty())))
}

/// `others`: the drop tiers of the base's other uniques.
fn rank_on_base(own: u8, base: &str, others: Vec<u8>, listed: bool) -> Option<String> {
    let n = others.len() + 1;
    let (low, high) = (*others.iter().min()?, *others.iter().max()?);
    if !listed {
        return None;
    }
    Some(match (low.min(own), high.max(own)) {
        _ if low > own => format!("rarest of {n} on {base}"),
        _ if high < own => format!("most common of {n} on {base}"),
        (a, b) if a == b => format!("all {n} on {base} are T{own}"),
        (a, b) => format!("{n} on {base}: T{a} to T{b}"),
    })
}

/// The explicit trade id of a mod's text, read by the item's class where a
/// wording has a local and a global stat.
fn explicit_id(data: &GameData, text: &str, category: Option<&ItemCategory>) -> Option<String> {
    unique::stat_match_texts(text).iter().find_map(|text| {
        let found = data.stat_or_group_by_match(text)?;
        let own = match &found {
            StatOrGroup::Group(g) if matches!(g.resolve, StatGroupResolver::Select { .. }) => resolve_group(g.clone(), text, ModifierType::Explicit, category, None),
            _ => None,
        };
        let stats = own.map_or_else(|| found.into_stats(), |s| vec![s]);
        stats.iter().filter(|s| s.matcher(text).is_some()).find_map(|s| s.trade.ids.get("explicit")?.first().cloned())
    })
}

/// The uniques on a base. Reads the whole list.
pub fn uniques_on(data: &GameData, base: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let needle = format!("\"unique\":{{\"base\":{}", serde_json::Value::from(base));
    for u in data.items(&needle, &[]) {
        if u.namespace == Namespace::Unique && u.unique.as_ref().is_some_and(|x| x.base == base) && !out.contains(&u.ref_name) { out.push(u.ref_name) }
    }
    out
}

/// The trade site's page for one Foulborn kind of a unique. A mod the stat
/// data can't read is left out, so the search is never narrower than the kind.
pub fn foul_url(client: &Client, data: &GameData, league: &str, info: &BaseType, adds: &[String]) -> String {
    let base = info.unique.as_ref().map(|u| &u.base);
    let record = base.and_then(|b| data.items_by_ref(Namespace::Item, b)?.into_iter().next());
    let category = record.as_ref().and_then(|b| b.craftable.as_ref()).map(|c| &c.category);
    let mut ids: Vec<String> = vec![];
    for mod_text in adds {
        let whole = explicit_id(data, mod_text, category);
        let found = whole.map_or_else(|| mod_text.split('\n').filter_map(|l| explicit_id(data, l, category)).collect(), |id| vec![id]);
        for id in found { if !ids.contains(&id) { ids.push(id) } }
    }
    let mut query = json!({ "status": { "option": "securable" }, "name": info.name, "filters": { "misc_filters": { "filters": { "foulborn_item": { "option": "true" } } } } });
    if let Some(t) = record.as_ref().map(|b| &b.name).or(base) { query["type"] = t.as_str().into() }
    if !ids.is_empty() { query["stats"] = json!([{ "type": "and", "filters": ids.iter().map(|id| json!({ "id": id })).collect::<Vec<_>>() }]) }
    crate::client::trade_link(&client.options(), league, &json!({ "query": query, "sort": { "price": "asc" } }), None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prices::units::PriceUnit;
    use std::path::Path;
    use woke_core::Game;

    /// Rows of (type, name, variant, chaos) as a loaded price book.
    fn book(poe2: bool, rows: &[(&str, &str, Option<&str>, f64)]) -> PriceBook {
        let line = |(_, n, v, c): &(&str, &str, Option<&str>, f64)| {
            let variant = v.map_or(String::new(), |v| format!("\"variant\":{},", serde_json::Value::from(v)));
            format!("{{\"name\":{},{variant}\"chaos\":{c},\"graph\":[]}}", serde_json::Value::from(*n))
        };
        let blocks: Vec<String> = rows.iter().map(|r| format!("{{\"type\":\"{}\",\"url\":\"\",\"lines\":[{}]}}", r.0, line(r))).collect();
        PriceBook::read(format!("[{}]", blocks.join(",")), "Test", poe2, 1.0).unwrap()
    }
    struct Shop {
        data: GameData,
        tips: Tips,
        book: PriceBook,
        unid: Vec<(&'static str, Kept)>,
    }
    fn shop(game: Game, rows: &[(&str, &str, Option<&str>, f64)]) -> Shop {
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let data = GameData::load(&public, game).unwrap();
        Shop { tips: Tips::load(&public, &data), book: book(game == Game::Poe2, rows), unid: vec![], data }
    }
    impl Shop {
        fn list(&self, item: &ParsedItem) -> List {
            let rates = self.book.rates(PriceUnit::Exalt);
            Ask { data: &self.data, item, book: &self.book, rates, tips: &self.tips, no_full_stack: false, bases: &[], has_vaults: true, unid: &|n| self.unid.iter().find(|u| u.0 == n).map_or(Kept::Unknown, |u| u.1) }.list()
        }
        fn item(&self, ns: Namespace, name: &str) -> ParsedItem {
            let info = self.data.items_by_ref(ns, name).unwrap().remove(0);
            super::super::made::make(&self.data, &info, false, None).unwrap()
        }
    }
    fn titles(l: &List) -> Vec<&str> {
        l.sections.iter().map(|s| s.title.as_str()).collect()
    }
    fn section<'a>(l: &'a List, title: &str) -> &'a Section {
        l.sections.iter().find(|s| s.title == title).unwrap_or_else(|| panic!("no {title} in {:?}", titles(l)))
    }

    #[test]
    fn a_ring_of_lost_unity_shows_the_recipe() {
        let s = shop(Game::Poe1, &[("Currency", "Divine Orb", None, 200.0), ("UniqueAccessory", "The Will of Xoph", None, 10.0), ("UniqueAccessory", "Lost Unity", None, 400.0)]);
        let l = s.list(&s.item(Namespace::Unique, "The Will of Xoph"));
        let r = section(&l, "Lost Unity recipe");
        assert_eq!(r.rows.len(), 6);
        assert!(r.rows[0].own && r.rows[5].lead.as_deref() == Some("Makes"));
        assert_eq!(r.sum, Some(SumLine { label: "Parts", value: "10 c".into(), missing: 4, makes: Some("2 div".into()), gain: None }));
    }

    #[test]
    fn a_card_says_what_its_stack_gives() {
        let s = shop(Game::Poe1, &[("Currency", "Divine Orb", None, 200.0), ("DivinationCard", "The Doctor", None, 1000.0), ("UniqueAccessory", "Headhunter", Some("Leather Belt"), 10000.0)]);
        let l = s.list(&s.item(Namespace::DivinationCard, "The Doctor"));
        let r = section(&l, "Full Stack");
        assert_eq!((r.rows[0].qty, r.rows[1].info.name.as_str()), (Some(8.0), "Headhunter"));
        assert_eq!(r.sum.as_ref().unwrap().gain.as_deref(), Some("+10 div"));
        assert!(!titles(&l).contains(&"The Doctor gives"));
    }

    #[test]
    fn a_scarab_lists_its_family_priciest_first() {
        let s = shop(Game::Poe1, &[("Currency", "Divine Orb", None, 200.0), ("Scarab", "Ambush Scarab", None, 1.0), ("Scarab", "Ambush Scarab of Containment", None, 30.0)]);
        let l = s.list(&s.item(Namespace::Item, "Ambush Scarab"));
        let f = section(&l, "Ambush Scarabs");
        assert!(f.family && f.rows[0].info.ref_name == "Ambush Scarab of Containment");
        assert!(f.rows.iter().any(|r| r.own));
        assert_eq!(f.summary(&s.book.rates(PriceUnit::Exalt)), Some(("top 30".into(), Some("chaos"))));
        assert!(f.says_summary(&s.book.rates(PriceUnit::Exalt)), "its first row is the top price");
        let turned = Section { rows: f.rows.iter().rev().cloned().collect(), ..Section::default() };
        assert!(!turned.says_summary(&s.book.rates(PriceUnit::Exalt)));
    }

    #[test]
    fn a_fragment_set_reads_whole_with_its_total() {
        let names = ["Sacrifice at Dawn", "Sacrifice at Midnight", "Sacrifice at Noon", "Sacrifice at Dusk"];
        let rows: Vec<_> = names.iter().map(|n| ("Fragment", *n, None, 2.0)).chain([("Currency", "Divine Orb", None, 200.0)]).collect();
        let s = shop(Game::Poe1, &rows);
        let l = s.list(&s.item(Namespace::Item, "Sacrifice at Dawn"));
        let set = section(&l, "Related to Sacrifice at Dawn");
        assert_eq!((set.rows.len(), set.sum.as_ref().unwrap().value.as_str()), (4, "8 c"));
        assert!(titles(&l).contains(&"Drops in Sacrifice at Dawn"));
    }

    #[test]
    fn a_crisis_fragment_shows_what_its_boss_drops_and_a_lineage_gem_where_it_falls() {
        let mut s = shop(Game::Poe2, &[("Currency", "Divine Orb", None, 200.0), ("Currency", "Exalted Orb", None, 2.0), ("Currency", "Ancient Crisis Fragment", None, 40.0), ("Currency", "Faded Crisis Fragment", None, 20.0), ("Currency", "Weathered Crisis Fragment", None, 30.0),
            ("UniqueArmours", "Morior Invictus", Some("Grand Regalia"), 30.0), ("UniqueJewels", "Prism of Belief", Some("Diamond"), 0.1), ("LineageSupportGems", "Arbiter's Ignition", None, 1000.0), ("LineageSupportGems", "Rakiata's Flow", None, 400.0), ("LineageSupportGems", "Kaom's Madness", None, 10.0)]);
        // poe.ninja's price of a rolled one is no drop's: nothing is said until unidentified copies were looked up.
        let l = s.list(&s.item(Namespace::Item, "Weathered Crisis Fragment"));
        let d = section(&l, "Drops from The Arbiter of Ash");
        assert_eq!(d.rows.iter().filter(|r| r.unid.is_some()).map(|r| (r.info.ref_name.as_str(), r.price)).collect::<Vec<_>>(), [("Morior Invictus", None), ("Prism of Belief", None)]);
        assert_eq!(d.totals[1].value, "?");
        s.unid = vec![("Morior Invictus", Kept::Sells { chaos: 100., listings: 1846., at: 1. }), ("Prism of Belief", Kept::Asked)];
        assert_eq!(section(&s.list(&s.item(Namespace::Item, "Weathered Crisis Fragment")), "Drops from The Arbiter of Ash").totals[1].value, "…");
        // One with too few listed is left out, and named.
        s.unid[1].1 = Kept::TooFew { at: 1. };
        let l = s.list(&s.item(Namespace::Item, "Weathered Crisis Fragment"));
        let d = section(&l, "Drops from The Arbiter of Ash");
        assert_eq!(d.rows.iter().take(2).map(|r| (r.info.ref_name.as_str(), r.tag.as_deref())).collect::<Vec<_>>(), [("Arbiter's Ignition", Some("6%")), ("Morior Invictus", Some("41%"))]);
        // 41% of 100 and 6% of 1,000.
        assert_eq!(d.totals.iter().map(|t| (t.label.as_str(), t.value.as_str())).collect::<Vec<_>>(), [("One of Each Fragment", "45 ex"), ("Average Loot per Kill", "51 ex")]);
        assert!(d.totals[1].tip.as_ref().unwrap().contains("Prism of Belief"));
        assert!(titles(&l).contains(&"Crisis fragments"));

        let l = s.list(&s.item(Namespace::Gem, "Kaom's Madness"));
        let d = section(&l, "Drops from Manoki, the Chosen");
        assert_eq!(d.rows.iter().map(|r| (r.info.ref_name.as_str(), r.tag.as_deref().unwrap(), r.own)).collect::<Vec<_>>()[..2], [("Rakiata's Flow", "~2%", false), ("Kaom's Madness", "~15%", true)]);
        assert_eq!((d.rows.len(), d.rows[0].from.unwrap().raises().len(), d.totals.len()), (4, 2, 0));
    }

    /// Every unique a boss drops, in both games.
    #[test]
    fn a_boss_unique_shows_its_boss_and_what_else_falls_there() {
        let s = shop(Game::Poe2, &[("Currency", "Divine Orb", None, 200.0), ("Currency", "Exalted Orb", None, 2.0), ("UniqueAccessories", "Reins of the Lord", Some("Scarlet Pendant"), 40.0), ("UniqueWeapons", "Penance", None, 900.0)]);
        let l = s.list(&s.item(Namespace::Unique, "Reins of the Lord"));
        let d = section(&l, "Drops from Sevira, Sovereign of Silas");
        assert_eq!(d.rows.iter().take(2).map(|r| (r.info.ref_name.as_str(), r.tag.as_deref().unwrap(), r.own)).collect::<Vec<_>>(), [("Penance", "4%", false), ("Reins of the Lord", "25%", true)]);
        assert_eq!((d.rows.len(), d.totals.len()), (12, 0));
        let l = s.list(&s.item(Namespace::Unique, "Temporalis"));
        let own = section(&l, "Drops from Zarokh, the Eternal").rows.iter().find(|r| r.own).unwrap();
        assert_eq!((own.tag.as_deref(), own.tag_tip.as_deref()), (Some("?"), Some("Only with The Last Flame, level 80+.")));
        for (f, n) in boss2::fights().iter().flat_map(|f| f.drops.keys().map(move |n| (f, n))) {
            if s.data.items_by_ref(Namespace::Unique, n).is_none_or(|l| l.is_empty()) { continue }
            let l = s.list(&s.item(Namespace::Unique, n));
            assert!(section(&l, &format!("Drops from {}", f.name)).rows.iter().any(|r| r.own), "{n}");
        }
        let s = shop(Game::Poe1, &[("Currency", "Divine Orb", None, 200.0)]);
        for (boss, n) in BOSS_DROPS.iter().flat_map(|(b, l)| l.iter().map(move |n| (b, n))) {
            assert!(s.data.items_by_ref(Namespace::Unique, n).is_some_and(|l| !l.is_empty()), "{n} of {boss}");
            let l = s.list(&s.item(Namespace::Unique, n));
            assert!(l.sections.iter().any(|x| x.key.starts_with("from:") || x.key == "boss" && x.shown_rows(false).iter().any(|r| r.own)), "{n} of {boss}");
        }
        let l = s.list(&s.item(Namespace::Unique, "Craiceann's Chitin"));
        assert!(section(&l, "Drops from Craiceann, First of the Deep").rows.len() == 4 && !titles(&l).iter().any(|t| t.starts_with("Related to")));
        let l = s.list(&s.item(Namespace::Unique, "The Original Scripture"));
        let rows: Vec<&str> = l.sections.iter().flat_map(|x| &x.rows).filter(|r| !r.own).map(|r| r.info.ref_name.as_str()).collect();
        assert_eq!(rows.len(), rows.iter().collect::<HashSet<_>>().len(), "{rows:?}");
    }

    #[test]
    fn poe2_has_its_own_families_and_no_drops() {
        let s = shop(Game::Poe2, &[("Currency", "Divine Orb", None, 200.0), ("Currency", "Exalted Orb", None, 2.0)]);
        let l = s.list(&s.item(Namespace::Item, "Exalted Orb"));
        let own = l.sections[0].rows.iter().find(|r| r.own).unwrap();
        assert_eq!(own.price, Some(CurrencyValue { min: 2.0, max: 2.0, currency: "chaos" }));
        assert!(l.tier.is_none() && l.sections.iter().all(|s| !s.key.starts_with("from:")));
    }

}
