//! The Loot rules' settings (currency-settings.ts): defaults, reading a saved
//! config, and the numbers a Strictness level makes of them.

use crate::cats::{Cat, Kind, Mode, kind_of_key};
use crate::rows::{WOMBGIFTS, WOMBGIFT_BANDS, wombgift_row};
use crate::style::Patch;
use crate::tuning::{Game, TuningId};
use crate::weight_settings::within;
use crate::{Ctx, Str, js};
use indexmap::IndexMap;
use serde::{Serialize, Serializer};
use serde_json::Value;

pub const TYPE: &str = "woke->currency";
pub const STEP_NAMES: [&str; 6] = ["Hidden", "Small", "Normal", "Decent", "Big", "Tink"];
pub const EXCEPTIONAL: [&str; 7] = ["twice", "socket", "q28", "socketc", "q25", "q23", "q21"];

/// The PoE 2 numbers (loot-numbers2.ts), in exalted-sized prices.
pub mod poe2 {
    pub const LINE: f64 = 0.02;
    pub const FROM: [f64; 4] = [0.1, 0.3, 1.0, 6.0];
    pub const SLOT_FLOOR: [f64; 7] = [0.005, 0.01, 0.02, 0.1, 0.2, 0.4, 0.8];
    pub const CURRENCY: [f64; 5] = [0.1, 0.25, 1.0, 2.5, 10.0];
    pub const CURRENCY_STRICT: [f64; 7] = [1.0, 1.0, 1.0, 1.0, 1.0, 2.5, 4.0];
    pub const BIG_FLOOR: [f64; 7] = [0.0, 0.0, 0.0, 2.0, 2.0, 4.0, 4.0];
    pub const KEPT_MIN: (usize, f64) = (3, 0.015);
    pub const MIN_CARDS: [f64; 7] = [0.0, 0.0, 0.0, 0.2, 0.2, 0.2, 0.2];
    pub const MIN_UNIQUES: [f64; 7] = [0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 0.5];
    pub const EST_MIN: f64 = 0.1;
}

/// What an exalt (PoE 2) and a divine cost in chaos.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PerUnit {
    pub exalt: Option<f64>,
    pub divine: Option<f64>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Unit {
    #[serde(rename = "ex")]
    Exalt,
    #[serde(rename = "div")]
    Divine,
}
/// A price you set in exalts or divines: it stays that many of them when their own price moves.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Typed {
    #[serde(rename = "in")]
    pub unit: Unit,
    pub n: f64,
    /// The price in chaos kept beside it. Another one there now: this says nothing of it.
    pub chaos: f64,
}
impl Typed {
    fn read(v: &Value) -> Option<Typed> {
        let unit = match v["in"].as_str()? {
            "ex" => Unit::Exalt,
            "div" => Unit::Divine,
            _ => return None,
        };
        Some(Typed { unit, n: within(&v["n"], 1e-9, 1e9)?, chaos: within(&v["chaos"], 1e-9, 1e9)? })
    }
    fn holds(&self, chaos: f64) -> bool {
        (self.chaos - chaos).abs() <= chaos.abs() * 1e-9
    }
    fn now(self, rates: PerUnit) -> Typed {
        let per = match self.unit {
            Unit::Exalt => rates.exalt,
            Unit::Divine => rates.divine,
        };
        // A hair under, so what is worth exactly that many still counts.
        per.filter(|p| p.is_finite() && *p > 0.0).map_or(self, |p| Typed { chaos: self.n * p * (1.0 - 1e-9), ..self })
    }
}

/// What you changed on one item.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct ItemEdit {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// What you typed it in, when not chaos.
    #[serde(rename = "priceIn", skip_serializing_if = "Option::is_none")]
    pub price_in: Option<Typed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supply: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mult: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<Patch>,
    /// The step one of it never goes under.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<u8>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub priced: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
}
impl ItemEdit {
    pub fn read(v: &Value) -> Option<ItemEdit> {
        let step = |k: &str, lo: f64| within(&v[k], lo, 5.0).filter(|n| n.fract() == 0.0).map(|n| n as u8);
        let supply = within(&v["supply"], 1.0, 100_000.0).filter(|n| n.fract() == 0.0);
        let e = ItemEdit {
            step: step("step", 0.0),
            price: within(&v["price"], 0.0001, 1e7),
            price_in: Typed::read(&v["priceIn"]).filter(|t| v["price"].as_f64().is_some_and(|p| t.holds(p))),
            supply,
            mult: within(&v["mult"], 0.2, 4.0),
            look: Patch::read(&v["look"]),
            min: step("min", 1.0),
            // Always show wins over it.
            priced: v["priced"] == true && supply != Some(1.0),
            gone: false,
        };
        (e != ItemEdit::default()).then_some(e)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Faint {
    pub on: bool,
    pub until: f64,
}
pub type Edits = IndexMap<Str, ItemEdit>;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Currency {
    pub on: bool,
    pub line: f64,
    pub from: [f64; 4],
    pub bias: IndexMap<Str, f64>,
    pub items: Edits,
    /// Your own look of a step, 1 to 5.
    #[serde(serialize_with = "steps")]
    pub steps: [Patch; 6],
    pub cats: IndexMap<Str, Patch>,
    pub mult: Option<f64>,
    pub off_by: IndexMap<Str, Vec<u8>>,
    pub rulers: IndexMap<Str, [f64; 5]>,
    /// The starts you set in exalts or divines, by ruler; "all" has the line, then `from`.
    #[serde(rename = "startsIn", skip_serializing_if = "IndexMap::is_empty")]
    pub starts_in: IndexMap<Str, [Option<Typed>; 5]>,
    /// Section modes, and other small switches under their own keys.
    pub cat_mode: IndexMap<Str, Value>,
    pub faint: Faint,
    pub map_from: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_normal: Option<Mode>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_avg: Vec<Str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub boss_in: Vec<Str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_cut: Option<Str>,
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub exceptional: IndexMap<Str, f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chase_look: Option<Str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_look: Option<Str>,
    /// "vivid": each section its own colours.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub palette: Option<Str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gold_sound: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gold_small: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_off: Option<Str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tuning: Option<TuningId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review: Option<Value>,
    #[serde(rename = "divV", skip_serializing_if = "Option::is_none")]
    pub div_v: Option<u8>,
    pub slot_v: u8,
    pub gold: [f64; 5],
}

fn steps<S: Serializer>(v: &[Patch; 6], s: S) -> Result<S::Ok, S::Error> {
    s.collect_map(v.iter().enumerate().filter(|(_, p)| !p.is_empty()).map(|(i, p)| (i.to_string(), p)))
}

/// `/^[a-z]{1,20}2?$/`.
pub fn section_id(s: &str) -> bool {
    let s = s.strip_suffix('2').unwrap_or(s);
    (1..=20).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase())
}
/// `/^[^"\n]{1,80}$/`.
fn item_name(s: &str) -> bool {
    !s.contains(['"', '\n']) && (1..=80).contains(&js::len(s))
}
fn whole(v: &Value, lo: f64, hi: f64) -> Option<f64> {
    within(v, lo, hi).filter(|n| n.fract() == 0.0)
}
fn fields(v: &Value) -> impl Iterator<Item = (&String, &Value)> {
    v.as_object().into_iter().flatten()
}

impl Currency {
    pub fn defaults(game: Game) -> Currency {
        let p2 = game == Game::Poe2;
        Currency {
            on: false,
            line: if p2 { poe2::LINE } else { 0.2 },
            from: if p2 { poe2::FROM } else { [1.0, 3.0, 10.0, 60.0] },
            bias: IndexMap::new(),
            items: IndexMap::new(),
            steps: Default::default(),
            cats: IndexMap::new(),
            mult: None,
            off_by: [(Str::from("all"), vec![])].into(),
            rulers: if p2 { [(Str::from("currency"), poe2::CURRENCY)].into() } else { IndexMap::new() },
            starts_in: IndexMap::new(),
            cat_mode: IndexMap::new(),
            faint: Faint { on: false, until: 1.25 },
            map_from: 1,
            map_normal: None,
            not_avg: vec![],
            boss_in: vec![],
            size_cut: None,
            exceptional: IndexMap::new(),
            chase_look: None,
            map_look: None,
            palette: None,
            gold_sound: None,
            gold_small: None,
            start_off: None,
            tuning: None,
            review: None,
            div_v: None,
            slot_v: 1,
            gold: [1.0, 500.0, 3000.0, 10000.0, 50000.0],
        }
    }

    /// A saved config, anything odd in it dropped (normalizeCurrency).
    pub fn read(c: &Value, game: Game) -> Currency {
        let d = Currency::defaults(game);
        let mut from = d.from;
        if let Some(l) = c["from"].as_array().filter(|l| l.len() == 4) {
            for (at, v) in from.iter_mut().zip(l) {
                *at = within(v, 0.01, 1e6).unwrap_or(*at);
            }
        }
        // Those with units are put in order at today's rates.
        let has_units = |k: &str| c["startsIn"][k].as_array().is_some_and(|l| l.len() == 5);
        if !has_units("all") {
            for i in 1..4 {
                from[i] = from[i].max(from[i - 1]);
            }
        }
        let mut bias = IndexMap::new();
        let mut set = |k: &str, v: Option<f64>| {
            if let Some(v) = v.filter(|v| section_id(k) && *v != 100.0) {
                bias.insert(Str::from(k), v);
            }
        };
        if c["bias"].is_object() || c["bias"].is_array() {
            fields(&c["bias"]).for_each(|(k, v)| set(k, whole(v, 20.0, 300.0)));
        } else {
            fields(&c["nudge"]).for_each(|(k, n)| set(k, whole(n, -4.0, 4.0).map(|n| js::round(100.0 * js::pow(1.25, -n))).filter(|v| (20.0..=300.0).contains(v))));
        }
        let mut steps: [Patch; 6] = Default::default();
        for (i, s) in steps.iter_mut().enumerate().skip(1) {
            *s = Patch::read(&c["steps"][i.to_string()]).unwrap_or_default();
        }
        let mut rulers = IndexMap::new();
        for (k, r) in fields(&c["rulers"]).filter(|(k, _)| section_id(k)) {
            let r: Option<Vec<f64>> = r.as_array().and_then(|r| r.iter().map(|x| within(x, 0.01, 1e6)).collect());
            if let Some(Ok(r)) = r.filter(|r| r.is_sorted() || has_units(k)).map(<[f64; 5]>::try_from) {
                rulers.insert(Str::from(k.as_str()), r);
            }
        }
        let line = within(&c["line"], 0.01, 10.0).unwrap_or(d.line);
        let listed = |k: &str| {
            let mut v = js::unique(c[k].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|n| item_name(n)).map(Str::from));
            v.sort();
            v
        };
        let text = |k: &str, of: &[&str]| c[k].as_str().filter(|s| of.contains(s)).map(Str::from);
        let gold: Option<Vec<f64>> = c["gold"].as_array().and_then(|g| g.iter().map(|x| whole(x, 1.0, 1e7)).collect());
        let mut exceptional = IndexMap::new();
        if c["exceptional"].is_object() {
            for id in EXCEPTIONAL {
                let v = &c["exceptional"][id];
                let n = v.as_f64().or_else(|| v.as_str().map(js::number)).unwrap_or(f64::NAN);
                if (1.0..=500.0).contains(&n) {
                    exceptional.insert(Str::from(id), js::round(n * 100.0) / 100.0);
                }
            }
        }
        let starts_in = fields(&c["startsIn"]).filter(|(k, v)| section_id(k) && v.as_array().is_some_and(|l| l.len() == 5))
            .map(|(k, v)| (Str::from(k.as_str()), std::array::from_fn(|i| Typed::read(&v[i])))).collect();
        let mut out = Currency {
            on: c["on"].as_bool().unwrap_or(false),
            line,
            from,
            bias,
            items: split_gifts(game, fields(&c["items"]).filter(|(n, _)| item_name(n)).filter_map(|(n, e)| Some((Str::from(n.as_str()), ItemEdit::read(e)?))).collect()),
            steps,
            cats: fields(&c["cats"]).filter(|(k, v)| section_id(k) && v.as_object().is_some_and(|o| !o.is_empty())).filter_map(|(k, v)| Some((Str::from(k.as_str()), Patch::read(v)?))).collect(),
            mult: within(&c["mult"], 0.25, 4.0),
            off_by: off_by(c),
            slot_v: (c.is_null() || c["slotV"] == 1 || (line == d.line && from == d.from && rulers.is_empty())) as u8,
            rulers,
            starts_in,
            cat_mode: fields(&c["catMode"]).map(|(k, v)| (Str::from(k.as_str()), v.clone())).collect(),
            faint: Faint { on: c["faint"]["on"] == true, until: c["faint"]["until"].as_f64().filter(|n| *n != 0.0).unwrap_or(1.25) },
            map_from: whole(&c["mapFrom"], 1.0, 17.0).map_or(1, |n| n as i64),
            map_normal: c["mapNormal"].as_str().and_then(Mode::parse),
            not_avg: listed("notAvg"),
            boss_in: listed("bossIn"),
            size_cut: text("sizeCut", &["on", "off"]),
            exceptional,
            chase_look: c["chaseLook"].as_str().filter(|s| matches!(s.as_bytes(), [b'A'..=b'Z', b'0'..=b'9'])).map(Str::from),
            map_look: text("mapLook", &["dark", "edge"]),
            palette: text("palette", &["vivid"]),
            gold_sound: (c["goldSound"] == false).then_some(false),
            gold_small: (c["goldSmall"] == true).then_some(true),
            start_off: c["startOff"].as_str().filter(|s| js::len(s) <= 100).map(Str::from),
            tuning: (c["tuning"] == "woke").then_some(TuningId::Woke),
            review: Some(&c["review"]).filter(|r| **r == true || **r == "drops").cloned(),
            div_v: within(&c["divV"], 1.0, 2.0).filter(|n| n.fract() == 0.0).map(|n| n as u8),
            gold: gold.filter(|g| g.is_sorted()).and_then(|g| g.try_into().ok()).unwrap_or(d.gold),
        };
        out.drop_old_units();
        out
    }

    /// A ruler's starts as they are kept: "all", a page or a section.
    fn kept(&self, key: &str) -> Option<[f64; 5]> {
        if key == "all" {
            let f = self.from;
            return Some([self.line, f[0], f[1], f[2], f[3]]);
        }
        self.rulers.get(key).copied()
    }
    /// A unit says how its price was set: gone with that price. Kept prices of two units can be out of
    /// order, as each has the rate of its day; with no unit left nothing puts them in order later.
    pub fn drop_old_units(&mut self) {
        let mut all = std::mem::take(&mut self.starts_in);
        all.retain(|k, l| {
            let now = self.kept(k);
            for (i, t) in l.iter_mut().enumerate() {
                *t = t.filter(|t| now.is_some_and(|n| t.holds(n[i])));
            }
            let any = l.iter().any(Option::is_some);
            if !any {
                let mut r = if k == "all" { Some(&mut self.from[..]) } else { self.rulers.get_mut(k).map(|r| &mut r[..]) };
                for i in 1..r.as_ref().map_or(0, |r| r.len()) {
                    let r = r.as_mut().unwrap();
                    r[i] = r[i].max(r[i - 1]);
                }
            }
            any
        });
        self.starts_in = all;
        for e in self.items.values_mut() {
            e.price_in = e.price_in.filter(|t| e.price.is_some_and(|p| t.holds(p)));
        }
    }
    /// What a section's starts are set in.
    pub fn units_of(&self, cat: Cat) -> [Option<Unit>; 5] {
        let key = [cat.as_str(), cat.kind().as_str()].into_iter().find(|k| self.rulers.contains_key(*k)).unwrap_or("all");
        self.starts_in.get(key).map_or([None; 5], |l| l.map(|t| t.map(|t| t.unit)))
    }
    /// The same to keep: each price as it is today, none put in order, and none under the least that
    /// can be read back. How many exalts or divines it is stays.
    pub fn of_today(&self, rates: PerUnit) -> Currency {
        let mut c = self.clone();
        c.drop_old_units();
        let mut units = std::mem::take(&mut c.starts_in);
        for (k, l) in &mut units {
            let Some(mut starts) = c.kept(k) else { continue };
            for (i, t) in l.iter_mut().enumerate() {
                let Some(t) = t else { continue };
                t.chaos = t.now(rates).chaos.clamp(0.01, if k == "all" && i == 0 { 10.0 } else { 1e6 });
                starts[i] = t.chaos;
            }
            if k == "all" {
                (c.line, c.from) = (starts[0], [starts[1], starts[2], starts[3], starts[4]]);
            } else {
                c.rulers.insert(k.clone(), starts);
            }
        }
        c.starts_in = units;
        c
    }
    /// What you set in exalts or divines at what those cost now. Without a rate it stays as it was.
    pub fn at_rates(&self, rates: PerUnit) -> Currency {
        let mut c = self.clone();
        c.drop_old_units();
        for (k, l) in std::mem::take(&mut c.starts_in) {
            let Some(mut starts) = c.kept(&k) else { continue };
            let l = l.map(|t| t.map(|t| t.now(rates)));
            for (at, t) in starts.iter_mut().zip(&l) {
                *at = t.map_or(*at, |t| t.chaos);
            }
            // A price set in chaos beside it can be passed: the steps stay in order.
            for i in if k == "all" { 2 } else { 1 }..5 {
                starts[i] = starts[i].max(starts[i - 1]);
            }
            let l: [Option<Typed>; 5] = std::array::from_fn(|i| l[i].map(|t| Typed { chaos: starts[i], ..t }));
            if k == "all" {
                c.line = starts[0];
                c.from = [starts[1], starts[2], starts[3], starts[4]];
            } else {
                c.rulers.insert(k.clone(), starts);
            }
            c.starts_in.insert(k, l);
        }
        for e in c.items.values_mut() {
            if let Some(t) = e.price_in {
                let t = t.now(rates);
                (e.price, e.price_in) = (Some(t.chaos), Some(t));
            }
        }
        c
    }

    pub fn vivid(&self) -> bool {
        self.palette.is_some()
    }
    pub fn tuning_id(&self) -> TuningId {
        self.tuning.unwrap_or_default()
    }
    /// A small switch kept beside the section modes.
    pub fn switch(&self, key: &str) -> Option<f64> {
        self.cat_mode.get(key)?.as_f64()
    }
    pub fn mode(&self, cat: Cat) -> Mode {
        self.cat_mode.get(cat.as_str()).filter(|v| !v.is_null()).map_or(cat.mode(), |v| v.as_str().and_then(Mode::parse).unwrap_or(Mode::Auto))
    }

    /// Settings from before prices counted per inventory slot (slotFollows).
    pub fn slot_follows(&mut self, cx: &Ctx, level: usize) {
        if self.slot_v == 1 {
            return;
        }
        let shown = shown_level(self.mult, level);
        let m = self.mult.unwrap_or_else(|| strict_mult(shown));
        let k = m / slot_mult(cx, shown);
        let r3 = |n: f64| js::precision(n, 3);
        let d = Currency::defaults(cx.game);
        if self.line != d.line {
            self.line = r3(self.line * k).max(0.01).min(10.0);
        }
        if self.from != d.from {
            self.from = self.from.map(|f| r3(f * m));
        }
        for r in self.rulers.values_mut() {
            for (i, v) in r.iter_mut().enumerate() {
                *v = r3(*v * if i > 0 { m } else { k });
            }
        }
        self.slot_v = 1;
    }
    /// PoE 2: settings from when prices were in exalted orbs (divReset).
    pub fn div_reset(&mut self) {
        if self.div_v == Some(2) {
            return;
        }
        let d = Currency::defaults(Game::Poe2);
        self.line = d.line;
        self.from = d.from;
        self.rulers = d.rulers;
        self.items.retain(|_, e| {
            (e.price, e.price_in) = (None, None);
            *e != ItemEdit::default()
        });
        self.slot_v = 1;
        self.div_v = Some(2);
    }
}

fn off_by(c: &Value) -> IndexMap<Str, Vec<u8>> {
    let mut out: IndexMap<Str, Vec<u8>> = [(Str::from("all"), vec![])].into();
    let mut put = |k: &str, v: &Value| {
        if let Some(list) = v.as_array().filter(|_| section_id(k)) {
            out.insert(Str::from(k), (1..=4).filter(|n| list.iter().any(|x| x.as_f64() == Some(*n as f64))).collect());
        }
    };
    match &c["offBy"] {
        Value::Object(o) => {
            let old = !o.contains_key("all");
            for (k, v) in o.iter().filter(|(k, _)| !(old && *k == "currency")) {
                put(k, v);
            }
            if old {
                put("all", o.get("currency").unwrap_or(&Value::Null));
            }
        }
        _ => put("all", &c["off"]),
    }
    out
}

// ---- Strictness ------------------------------------------------------------------

pub fn strict_mult(level: usize) -> f64 {
    js::round(js::pow(1.25, level as f64 - 2.0) * 20.0) / 20.0
}
/// The Strictness an own multiplier is nearest to; the filter's own without one.
pub fn shown_level(mult: Option<f64>, level: usize) -> usize {
    let Some(m) = mult else { return level };
    let far = |n: usize| libm::log(strict_mult(n) / m).abs();
    (1..7).fold(0, |a, n| if far(n) < far(a) { n } else { a })
}
/// League start mode shows no less than its level does.
pub fn start_capped(mult: Option<f64>, start: Option<usize>, level: usize) -> Option<f64> {
    match start {
        Some(s) if shown_level(mult, level) > s => Some(strict_mult(s)),
        _ => mult,
    }
}
pub fn slot_mult(cx: &Ctx, level: usize) -> f64 {
    if cx.poe2() { poe2::SLOT_FLOOR[level] / poe2::SLOT_FLOOR[2] } else { cx.tuning.slot_floor[level] / 0.2 }
}

/// The settings as one Strictness level reads them.
#[derive(Clone)]
pub struct Eff<'a> {
    pub cx: Ctx<'a>,
    pub c: &'a Currency,
    pub items: &'a Edits,
    pub mult: Option<f64>,
    /// The filter's own level, and the one shown after your own multiplier.
    pub base_level: usize,
    pub level: usize,
    /// League start mode's cap, when it's on.
    pub start: Option<usize>,
    pub line: f64,
    pub est_line: f64,
    pub from: [f64; 4],
    pub gold: [f64; 5],
    pub rulers: IndexMap<Str, [f64; 5]>,
}

impl<'a> Eff<'a> {
    /// `items`: your edits, which can hold more than the config's.
    pub fn new(cx: Ctx<'a>, c: &'a Currency, items: &'a Edits, base_level: usize, start: Option<usize>) -> Eff<'a> {
        let mult = start_capped(c.mult, start, base_level);
        let level = shown_level(mult, base_level);
        let k = slot_mult(&cx, level);
        let g = mult.unwrap_or_else(|| strict_mult(base_level));
        let mut gold = if g == 1.0 { c.gold } else { c.gold.map(|v| js::round(v * g).max(1.0)) };
        if c.gold_small.is_none() && level as f64 >= cx.tuning.gold_small_off_from {
            gold[0] = gold[1];
        }
        let big = if cx.poe2() { poe2::BIG_FLOOR[level] } else { 0.0 };
        let mut from = c.from;
        if big != 0.0 && from[2] < big {
            from = [from[0], from[1], big, from[3].max(big)];
        }
        let rulers = c
            .rulers
            .iter()
            .map(|(key, r)| {
                let mut r = *r;
                r[0] *= if cx.poe2() && kind_of_key(key) == Kind::Currency { poe2::CURRENCY_STRICT[level] } else { k };
                if big != 0.0 && r[3] < big {
                    r = [r[0], r[1], r[2], big, r[4].max(big)];
                }
                (key.clone(), r)
            })
            .collect();
        Eff { cx, c, items, mult, base_level, level, start, line: c.line * k, est_line: c.line.min(c.line * k), from, gold, rulers }
    }
    pub fn edit(&self, name: &str) -> Option<&ItemEdit> {
        self.items.get(name)
    }
    /// Where each step starts for a section.
    pub fn starts(&self, cat: Cat) -> [f64; 5] {
        if let Some(own) = self.rulers.get(cat.as_str()).or_else(|| self.rulers.get(cat.kind().as_str())) {
            return own.map(|v| v.max(own[0]));
        }
        let k = 100.0 / self.c.bias.get(cat.as_str()).unwrap_or(&100.0);
        let line = self.line * k;
        let f = self.from.map(|f| (f * k).max(line));
        [line, f[0], f[1], f[2], f[3]]
    }
    /// Steps switched off for a section.
    pub fn off_in(&self, cat: Cat) -> &[u8] {
        let o = &self.c.off_by;
        o.get(cat.as_str()).or_else(|| o.get(cat.kind().as_str())).or_else(|| o.get("all")).map_or(&[], |v| v)
    }
    pub fn faint(&self) -> bool {
        self.c.faint.on && self.mult.unwrap_or_else(|| strict_mult(self.base_level)) < self.c.faint.until
    }
}

/// What you set on a PoE 1 Wombgift while it was one row goes to each of its item levels (one set on
/// a level since stays).
fn split_gifts(game: Game, mut items: Edits) -> Edits {
    if game != Game::Poe1 {
        return items;
    }
    let old: Vec<(Str, ItemEdit)> = WOMBGIFTS.iter().filter_map(|n| Some((n.clone(), items.shift_remove(n)?))).collect();
    for (n, e) in old {
        for (_, text) in WOMBGIFT_BANDS {
            items.entry(wombgift_row(&n, text)).or_insert_with(|| e.clone());
        }
    }
    items
}
